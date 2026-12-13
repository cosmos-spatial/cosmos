use super::{audit, rank::{Rank, Span}, scan, super::{check, entry as sets, merge, super::{
    LineProjectionCost, ProjectedInterval, PublishedLineProjection as Projection, result::Output,
    scalar::{Numbers, Scalar, Value},
}}};
use crate::{
    error::{cancel_at, capacity_error, observe_at, require}, publication::encode::Writer,
    region_boolean::WORKING_SET_LIMIT,
};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_numeric::{FieldStorage, RationalRef, RationalSlot};
use cosmos_runtime::{BudgetedScratch, PreparedResult, ResourceLedger};
use ErrorStage::{CandidateConstruction, CandidateValidation, Commit, InputValidation, ResourceAdmission};

impl Projection {
    /// @brief 返回同帧投影之间最短的闭连接段。任一为空则结果为空，无最近对。
    /// @pre 锚与方向逐分量相同，否则返回 ContractMismatch，空输入也须同帧。
    /// @post 有交时取最小公共参数为单点。分离时选最短段中左端参数最小者。
    /// 结果独立持有帧和端点。方向反转可能改变并列选择，交换输入不影响结果。
    /// @complexity n、m 个区间共 O(n+m+1) 次精确比较，另计幅值位长与冻结字数。
    pub fn closest_span(&self, other: &Self) -> Result<Self> {
        self.closest_span_with_cancel(other, CancellationToken::empty())
    }

    /// 同步只读借用两个已核投影，暂存独占。预算、容量或取消失败不交付部分结果。
    pub fn closest_span_with_cancel(&self, other: &Self, cancel: CancellationToken<'_>) -> Result<Self> {
        self.closest_span_with_cost(other, cancel).map(|(value, _)| value)
    }

    /// 同时给出受控成本，原几何边数为零。非空结果可直接用 measure_length 量测间距。
    pub fn closest_span_with_cost(
        &self, other: &Self, cancel: CancellationToken<'_>,
    ) -> Result<(Self, LineProjectionCost)> {
        closest_projection_span(self, other, cancel, 0)
    }
}

/// 库内接入。冻结自持的最短连接段。空与并列规则同 closest_span。
/// 同步只读借用两个同帧投影，outer 仅含未由本层计入的在途工作集。
/// 借用的投影及取消状态由本层按身份计一次。预算、容量或取消失败不移交结果。
/// 与原生入口共用检查路径，两侧 n、m 个区间共 O(n+m+1) 次精确运算。
pub fn closest_projection_span(
    left: &Projection, right: &Projection, cancel: CancellationToken<'_>, outer: u64,
) -> Result<(Projection, LineProjectionCost)> {
    observe_at(cancel, InputValidation)?;
    let inputs = [left, right];
    let live = sets::borrowed(inputs, cancel)?;
    observe_at(cancel, ResourceAdmission)?;
    let fixed = control()?.checked_add(outer).ok_or_else(capacity_error)?;
    let ledger = ResourceLedger::new(live, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    execute(inputs, &ledger, cancel, |_| {}, || {})
}

pub(super) fn execute(
    inputs: [&Projection; 2], ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]), before_commit: impl FnOnce(),
) -> Result<(Projection, LineProjectionCost)> {
    let result = prepare(inputs, ledger, cancel, before_freeze);
    sets::complete(result, ledger, cancel, before_commit)
}

fn prepare<'l>(
    inputs: [&Projection; 2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<(PreparedResult<'l, u32>, usize)> {
    observe_at(cancel, InputValidation)?;
    sets::same_frame(inputs, cancel).map_err(cancel_at(InputValidation))?;
    observe_at(cancel, ResourceAdmission)?;
    let empty = inputs.iter().any(|p| p.is_empty());
    let bits = if empty { 32 } else { inputs[0].endpoint_bits(cancel)?.max(inputs[1].endpoint_bits(cancel)?) };
    observe_at(cancel, ResourceAdmission)?;
    let mut numbers = Numbers::new(bits, ledger, cancel).map_err(cancel_at(ResourceAdmission))?;
    observe_at(cancel, ResourceAdmission)?;
    let mut rank = if empty { None } else { Some(Rank::new(bits, ledger, cancel).map_err(cancel_at(ResourceAdmission))?) };
    observe_at(cancel, CandidateConstruction)?;
    let constructing = cancel_at(CandidateConstruction);
    let span = rank.as_mut().map(|r| scan::choose(inputs, r, &mut numbers)).transpose().map_err(constructing)?;
    let size = encode(inputs[0], span, None, 0, &mut numbers).map_err(constructing)?;
    let (frozen, count) = sets::freeze(ledger, cancel, size, before_freeze,
        |out, directory| encode(inputs[0], span, Some(out), directory, &mut numbers))?;
    observe_at(cancel, CandidateValidation)?;
    let data = Output { words: frozen.as_slice(), count };
    let validating = cancel_at(CandidateValidation);
    check::frame(inputs, &data, cancel).map_err(validating)?;
    if let Some(work) = &mut rank {
        audit::verify(inputs, &data, work, &mut numbers).map_err(validating)?;
    } else {
        require(count == 0 && (inputs[0].interval_count() == 0 || inputs[1].interval_count() == 0))?;
    }
    drop(rank);
    drop(numbers);
    observe_at(cancel, Commit)?;
    Ok((frozen.try_prepare_shared().map_err(|(error, _)| error)?, count))
}

fn encode(
    source: &Projection, span: Option<Span<'_>>, output: Option<&mut [u32]>, directory: usize,
    numbers: &mut Numbers<'_, '_>,
) -> Result<(usize, usize)> {
    let mut writer = Writer::new(output, directory, numbers.cancel);
    merge::frame(source, &mut writer)?;
    if let Some(span) = span { merge::emit(span, &mut writer, numbers)?; }
    writer.finish()
}

pub(super) fn control() -> Result<u64> {
    // 同帧集合已覆盖目录读写、投影比较叶路径及移交。再计跨度、掩码表、
    // 四层消根和逐项累加中活跃的有理视图、槽及返回控制。
    let extra = size_of::<(
        [Option<Span<'_>>; 10], [ProjectedInterval<'_>; 6], [Value<'_>; 12], [Scalar<'_>; 8],
        [RationalRef<'_, '_>; 96], [Option<RationalRef<'_, '_>>; 64], [&RationalRef<'_, '_>; 176],
        [RationalSlot<'_>; 64], [FieldStorage<'_, 22>; 6], [Option<Rank<'_>>; 3],
        [BudgetedScratch<'_, u32>; 4], [usize; 48],
    )>() as u64;
    sets::control()?.checked_add(extra).ok_or_else(capacity_error)
}
