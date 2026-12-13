use super::{check, merge, operation::Operation, super::{
    LineProjectionCost, LineProjectionFrameView, ProjectedInterval, PublishedLineProjection as Projection,
    result::Output, scalar::{Numbers, Scalar, Value, identical},
}};
use crate::{
    error::{cancel_at, capacity_error, observe_at, rejected, require},
    publication::encode::Writer, region_boolean::WORKING_SET_LIMIT,
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_numeric::{QuadraticRef, RadicalRef, RationalRef};
use cosmos_runtime::{BudgetedBuffer, PreparedResult, ResourceLedger, shared_result_control_cost};
use core::mem::size_of;
use ErrorStage::{CandidateConstruction, CandidateValidation, Commit, InputValidation, ResourceAdmission};

type Measured = (Projection, LineProjectionCost);

impl Projection {
    /// @brief 取两份同帧闭投影的并。相接即合并，未覆盖的独立点保留。
    /// @pre 两份已发布投影的锚和方向各分量必须等值。空集也检查参数帧。
    /// @post 返回自持投影。帧不符返回 ContractMismatch，失败无部分结果。
    /// @complexity A、B 个区间需 O(A+B) 次精确比较，另计幅值和真实记录字数。
    pub fn unite(&self, other: &Self) -> Result<Self> {
        self.unite_with_cancel(other, CancellationToken::empty())
    }

    /// 两份输入均只读，允许借用同一份。独占本次工作区，可取消。
    pub fn unite_with_cancel(&self, other: &Self, cancel: CancellationToken<'_>) -> Result<Self> {
        self.unite_with_cost(other, cancel).map(|(value, _)| value)
    }

    /// 同时给出完整受控成本。只处理参数集合，参与投影的原边数为零。
    pub fn unite_with_cost(&self, other: &Self, cancel: CancellationToken<'_>) -> Result<Measured> {
        unite_projections(self, other, cancel, 0)
    }

    /// @brief 取两份同帧闭投影的普通交。仅有端点相接也产生一个独立点。
    /// @pre 锚与方向必须分别等值。原几何无需仍然存活。
    /// @post 结果自持。帧不符返回 ContractMismatch，失败无部分结果。
    /// @complexity A、B 个区间需 O(A+B) 次精确比较，另计幅值和真实记录字数。
    pub fn intersect(&self, other: &Self) -> Result<Self> {
        self.intersect_with_cancel(other, CancellationToken::empty())
    }

    /// 两份输入均只读，允许借用同一份。独占本次工作区，可取消。
    pub fn intersect_with_cancel(&self, other: &Self, cancel: CancellationToken<'_>) -> Result<Self> {
        self.intersect_with_cost(other, cancel).map(|(value, _)| value)
    }

    /// 返回完整成本。原几何边数为零，投影共同占用不表示原平面几何必然相交。
    pub fn intersect_with_cost(&self, other: &Self, cancel: CancellationToken<'_>) -> Result<Measured> {
        intersect_projections(self, other, cancel, 0)
    }
}

/// 库内同帧闭并。outer 为除投影本体、存储及取消状态之外的在途工作集。
/// 同步借用两侧，重叠或相接时合并，返回自持结果。帧不合、取消或预算失败无交付。
/// 复杂度与 unite 相同，两侧共 n 段需 O(n+1) 次精确比较。
pub fn unite_projections(
    a: &Projection, b: &Projection, cancel: CancellationToken<'_>, outer: u64,
) -> Result<Measured> {
    combine([a, b], Operation::Union, cancel, outer)
}

/// 库内同帧普通交。保留独立接点，空输入同样检查帧。借用、成本及失败同 unite_projections。
pub fn intersect_projections(
    a: &Projection, b: &Projection, cancel: CancellationToken<'_>, outer: u64,
) -> Result<Measured> {
    combine([a, b], Operation::Intersection, cancel, outer)
}

fn combine(inputs: [&Projection; 2], op: Operation, cancel: CancellationToken<'_>, outer: u64) -> Result<Measured> {
    observe_at(cancel, InputValidation)?;
    let borrowed = borrowed(inputs, cancel)?;
    observe_at(cancel, ResourceAdmission)?;
    let fixed = control()?.checked_add(outer).ok_or_else(capacity_error)?;
    let ledger = ResourceLedger::new(borrowed, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    execute(inputs, op, &ledger, cancel, |_| {}, || {})
}

pub(super) fn execute(
    inputs: [&Projection; 2], op: Operation, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]), before_commit: impl FnOnce(),
) -> Result<Measured> {
    let result = prepare(inputs, op, ledger, cancel, before_freeze);
    complete(result, ledger, cancel, before_commit)
}

/// 已核验归属的冻结结果统一在最终取消观察之后移交。失败先退还全部暂存。
pub(super) fn complete(
    prepared: Result<(PreparedResult<'_, u32>, usize)>, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<Measured> {
    let result = prepared.and_then(|(owner, count)| {
        let snapshot = ledger.snapshot();
        let cost = LineProjectionCost {
            borrowed_bytes: snapshot.borrowed, peak_controlled_bytes: snapshot.high_water,
            result_allocation_bytes: owner.allocation_bytes(), projected_edge_count: 0,
        };
        before_commit();
        observe_at(cancel, Commit)?;
        let words = owner.finish_for_return().map_err(|(e, _)| e)?;
        Ok((Projection { words, count }, cost))
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    inputs: [&Projection; 2], op: Operation, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<(PreparedResult<'l, u32>, usize)> {
    observe_at(cancel, InputValidation)?;
    same_frame(inputs, cancel).map_err(cancel_at(InputValidation))?;
    observe_at(cancel, ResourceAdmission)?;
    let bits = inputs[0].endpoint_bits(cancel)?.max(inputs[1].endpoint_bits(cancel)?);
    observe_at(cancel, ResourceAdmission)?;
    let mut numbers = Numbers::new(bits, ledger, cancel).map_err(cancel_at(ResourceAdmission))?;
    observe_at(cancel, CandidateConstruction)?;
    let constructing = cancel_at(CandidateConstruction);
    let (records, body) = merge::encode(inputs, op, None, 0, &mut numbers).map_err(constructing)?;
    let (frozen, count) = freeze(ledger, cancel, (records, body), before_freeze,
        |out, directory| merge::encode(inputs, op, Some(out), directory, &mut numbers))?;
    observe_at(cancel, CandidateValidation)?;
    let actual = Output { words: frozen.as_slice(), count };
    check::output(inputs, op, &actual, &mut numbers).map_err(cancel_at(CandidateValidation))?;
    drop(numbers);
    observe_at(cancel, Commit)?;
    let owner = frozen.try_prepare_shared().map_err(|(e, _)| e)?;
    Ok((owner, count))
}

/// 同帧运算共用预计算的目录和载荷边界。写后冻结，核验由各自语义入口执行。
pub(super) fn freeze<'l>(
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>, (records, body): (usize, usize),
    before_freeze: impl FnOnce(&mut [u32]), write: impl FnOnce(&mut [u32], usize) -> Result<(usize, usize)>,
) -> Result<(BudgetedBuffer<'l, u32, Frozen>, usize)> {
    let constructing = cancel_at(CandidateConstruction);
    let count = records.checked_sub(1).ok_or_else(rejected)?;
    let total = records.checked_add(body).ok_or_else(capacity_error)?;
    let words = u32::try_from(total).map_err(|_| capacity_error())?;
    observe_at(cancel, CandidateConstruction)?;
    let layout = BufferLayout::for_capacity(u64::from(words))?;
    let mut buffer = BudgetedBuffer::try_allocate(ledger, layout)?;
    {
        let mut loan = buffer.loan();
        loan.fill_to(total, 0, cancel).map_err(constructing)?;
        let out = loan.as_mut_slice();
        let written = write(out, records).map_err(constructing)?;
        require(written == (records, total))?;
        before_freeze(out);
    }
    let frozen = buffer.freeze(total).map_err(|(e, _)| e)?;
    Ok((frozen, count))
}

pub(in crate::publication::line_projection) fn same_frame([a, b]: [&Projection; 2], cancel: CancellationToken<'_>) -> Result<()> {
    let (a, b) = (a.frame()?, b.frame()?);
    for (x, y) in a.origin.into_iter().chain(a.direction).zip(b.origin.into_iter().chain(b.direction)) {
        if !identical(x.into(), y.into(), cancel)? {
            return Err(Error { code: ErrorCode::ContractMismatch, stage: Some(InputValidation), input_index: None });
        }
    }
    Ok(())
}

pub(in crate::publication::line_projection) fn borrowed([a, b]: [&Projection; 2], cancel: CancellationToken<'_>) -> Result<u64> {
    let cost = |p: &Projection| p.allocation_bytes().checked_add(size_of::<Projection>() as u64).ok_or_else(capacity_error);
    let first = cost(a)?.checked_add(cancel.borrowed_state_bytes() as u64).ok_or_else(capacity_error)?;
    if core::ptr::eq(a, b) { return Ok(first); }
    first.checked_add(cost(b)?).ok_or_else(capacity_error)
}

pub(super) fn control() -> Result<u64> {
    let fixed = size_of::<(
        [ResourceLedger; 2], [CancellationToken<'_>; 20], [Operation; 8], [usize; 80],
        [Result<Measured>; 4], [LineProjectionFrameView<'_>; 6], [ProjectedInterval<'_>; 10],
        [RationalInputLimbs<'_>; 24], [Value<'_>; 40], [Scalar<'_>; 8], [RationalRef<'_, '_>; 16],
        [QuadraticRef<'_, '_, '_>; 8], [RadicalRef<'_, '_, '_>; 8], [Numbers<'_, '_>; 4],
        [Writer<'_, '_>; 4], [Output<'_>; 5], [PreparedResult<'_, u32>; 4],
        [BudgetedBuffer<'_, u32, Building>; 4], [BudgetedBuffer<'_, u32, Frozen>; 4],
    )>() as u64;
    let leaf = cosmos_support_checker::contour_event_numeric_leaf_bytes().ok_or_else(capacity_error)?;
    let shared = shared_result_control_cost::<u32>()?;
    fixed.checked_add(leaf).and_then(|n| n.checked_add(shared))
        .ok_or_else(capacity_error)
}
