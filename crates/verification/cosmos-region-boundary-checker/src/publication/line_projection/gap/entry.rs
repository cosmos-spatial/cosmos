use super::{check, scan, sign::{Limit, Scratch}, super::{
    LineProjectionCost, LineProjectionFrameView, ProjectedInterval, PublishedLineProjection as Projection,
    scalar::{Numbers, Scalar, Value}, sets::{borrowed, same_frame},
}};
use crate::{
    error::{cancel_at, capacity_error, observe_at, require}, region_boolean::WORKING_SET_LIMIT,
};
use core::{cmp::Ordering, mem::size_of};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::{FieldStorage, QuadraticRef, RadicalRef, RationalRef, RationalSlot};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use ErrorStage::{CandidateConstruction, CandidateValidation, Commit, InputValidation, ResourceAdmission};

type Measured = (Option<Ordering>, LineProjectionCost);

impl Projection {
    /// @brief 比较两份闭投影之间的最小欧氏间距与整纳米限值。接触的间距是零。
    /// @pre 两个有理参数帧须逐分量相同，否则返回 ContractMismatch，包括空集。
    /// @post 非空时给出实际间距相对限值的精确次序，任一为空时返回 None。
    /// @complexity 两侧 n、m 个区间共 O(n+m+1) 次精确运算，另计实际位长。
    pub fn compare_gap_nm(&self, other: &Self, limit_nm: u64) -> Result<Option<Ordering>> {
        self.compare_gap_nm_with_cancel(other, limit_nm, CancellationToken::empty())
    }

    /// 可取消的同帧间距比较。限值为零可区分相交与严格分离。
    /// 只读借用两份已核输入，独占本次暂存。容量、预算或取消失败无比较结果。
    pub fn compare_gap_nm_with_cancel(
        &self, other: &Self, limit_nm: u64, cancel: CancellationToken<'_>,
    ) -> Result<Option<Ordering>> {
        self.compare_gap_nm_with_cost(other, limit_nm, cancel).map(|(value, _)| value)
    }

    /// 同时返回受控成本。内联结果不留存任何借用和申请，不重新处理原始几何边。
    pub fn compare_gap_nm_with_cost(
        &self, other: &Self, limit_nm: u64, cancel: CancellationToken<'_>,
    ) -> Result<Measured> {
        compare_projection_gap(self, other, limit_nm, cancel, 0)
    }
}

/// 库内接入。精确比较最小间距与整纳米限值。任一为空时无最近对。
/// 同步只读借用两个同帧投影，outer 仅含未由本层计入的在途工作集。
/// 借用的投影及取消状态由本层按身份计一次。预算、容量或取消失败不移交结果。
/// 与原生入口共用检查路径，两侧 n、m 个区间共 O(n+m+1) 次精确运算。
pub fn compare_projection_gap(
    left: &Projection, right: &Projection, limit_nm: u64, cancel: CancellationToken<'_>, outer: u64,
) -> Result<Measured> {
    observe_at(cancel, InputValidation)?;
    let inputs = [left, right];
    let live = borrowed(inputs, cancel)?;
    observe_at(cancel, ResourceAdmission)?;
    let fixed = control()?.checked_add(outer).ok_or_else(capacity_error)?;
    let ledger = ResourceLedger::new(live, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    execute(inputs, limit_nm, &ledger, cancel, |_| {}, || {})
}

pub(super) fn execute(
    inputs: [&Projection; 2], limit: u64, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_check: impl FnOnce(&mut Option<Ordering>), before_return: impl FnOnce(),
) -> Result<Measured> {
    let result = prepare(inputs, limit, ledger, cancel, before_check);
    ledger.seal()?;
    let actual = result?;
    let snapshot = ledger.snapshot();
    let cost = LineProjectionCost {
        borrowed_bytes: snapshot.borrowed, peak_controlled_bytes: snapshot.high_water,
        projected_edge_count: 0, result_allocation_bytes: 0,
    };
    before_return();
    observe_at(cancel, Commit)?;
    Ok((actual, cost))
}

fn prepare(
    inputs: [&Projection; 2], limit: u64, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_check: impl FnOnce(&mut Option<Ordering>),
) -> Result<Option<Ordering>> {
    observe_at(cancel, InputValidation)?;
    same_frame(inputs, cancel).map_err(cancel_at(InputValidation))?;
    let [a, b] = inputs;
    observe_at(cancel, ResourceAdmission)?;
    if a.is_empty() || b.is_empty() {
        let mut actual = None;
        before_check(&mut actual);
        observe_at(cancel, CandidateValidation)?;
        require(actual.is_none() && (a.interval_count() == 0 || b.interval_count() == 0))?;
        return Ok(actual);
    }
    let mut bits = a.endpoint_bits(cancel)?.max(b.endpoint_bits(cancel)?).max(64);
    if limit > 0 {
        for q in a.frame()?.direction {
            let n = q.numerator_limbs().len().max(q.denominator_limbs().len());
            bits = bits.max((n as u64).checked_mul(32).ok_or_else(capacity_error)?);
        }
    }
    let admission = cancel_at(ResourceAdmission);
    observe_at(cancel, ResourceAdmission)?;
    let mut numbers = Numbers::new(bits, ledger, cancel).map_err(admission)?;
    observe_at(cancel, ResourceAdmission)?;
    let mut scratch = if limit == 0 { None } else { Some(Scratch::new(bits, ledger, cancel).map_err(admission)?) };
    observe_at(cancel, CandidateConstruction)?;
    let forward = cancel_at(CandidateConstruction);
    let mut actual = {
        let cut = scratch.as_mut().map(|s| s.limit(a, limit, &mut numbers)).transpose().map_err(forward)?;
        Some(scan::compare(inputs, cut, &mut numbers).map_err(forward)?)
    };
    before_check(&mut actual);
    observe_at(cancel, CandidateValidation)?;
    let validating = cancel_at(CandidateValidation);
    // 从另一份真实帧重算限值。逆向检查不借用正向暂存中的任何有效前缀。
    let cut = scratch.as_mut().map(|s| s.limit(b, limit, &mut numbers)).transpose().map_err(validating)?;
    check::verify(inputs, actual, cut, &mut numbers).map_err(validating)?;
    Ok(actual)
}

pub(super) fn control() -> Result<u64> {
    // 标量读取及全宽比较的叶路径沿用精确投影。另计两个扫描游标、限值、
    // 系数表、至多三次消根及根层的有理视图和逐项乘加控制。
    let local = size_of::<(
        [ResourceLedger; 2], [CancellationToken<'_>; 24], [usize; 96], [Result<Measured>; 5],
        [LineProjectionFrameView<'_>; 6], [ProjectedInterval<'_>; 12], [Value<'_>; 32],
        [Scalar<'_>; 10], [RationalInputLimbs<'_>; 32], [Numbers<'_, '_>; 4],
        [QuadraticRef<'_, '_, '_>; 8], [RadicalRef<'_, '_, '_>; 8], [RationalRef<'_, '_>; 104],
        [Option<RationalRef<'_, '_>>; 48], [&RationalRef<'_, '_>; 128], [RationalSlot<'_>; 48],
        [FieldStorage<'_, 13>; 6], [Scratch<'_>; 4], [Limit<'_>; 5], [BudgetedScratch<'_, u32>; 6],
    )>() as u64;
    let leaf = cosmos_support_checker::contour_event_numeric_leaf_bytes().ok_or_else(capacity_error)?;
    local.checked_add(leaf).ok_or_else(capacity_error)
}
