use super::{change::Change, check, super::{
    LineProjectionCost, LineProjectionFrame, LineProjectionFrameView, ProjectedInterval,
    PublishedLineProjection as Projection, entry::{frame_inputs, include_frame, read_frame},
    result::Output, scalar::{Numbers, Scalar, Value}, source::span,
}};
use crate::{
    error::{cancel_at, capacity_error, observe_at, require},
    publication::encode::Writer, region_boolean::WORKING_SET_LIMIT,
};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_numeric::{FieldStorage, NaturalCapacity, RationalRef};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger, shared_result_control_cost};
use core::mem::size_of;
use ErrorStage::{CandidateConstruction, CandidateValidation, Commit, InputValidation, ResourceAdmission};

type Measured = (Projection, LineProjectionCost);

impl Projection {
    /// @brief 在同一条有理直线上换锚点、方向或参数单位，实际点集保持不变。
    /// @pre 新帧有理分量必须规范且方向非零。即使输入为空，两条直线也须重合。
    /// @post 反向时重排所有区间和每对端点。结果自持，帧不合法返回 ContractMismatch。
    /// @complexity N 个区间需 O(N+1) 次精确运算，另计分量位长和实际载荷字数。
    pub fn reframe(&self, frame: LineProjectionFrame<'_>) -> Result<Self> {
        self.reframe_with_cancel(frame, CancellationToken::empty())
    }

    /// 只读借用原投影与新帧，调用使用独占暂存，失败无部分结果。
    pub fn reframe_with_cancel(&self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>) -> Result<Self> {
        self.reframe_with_cost(frame, cancel).map(|(value, _)| value)
    }

    /// 同时返回受控成本。直接变换投影参数，不再读原平面几何，参与投影的原边数为零。
    pub fn reframe_with_cost(&self, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>) -> Result<Measured> {
        reframe_projection(self, frame, cancel, 0)
    }
}

/// 库内同线换帧。outer 不含本层借用的原投影、新帧幅值和取消状态。
/// 非重合、方向为零或分量不规范时拒绝，失败无部分输出。结果自持，反向时重排。
/// 同步只读输入，独占暂存。与 reframe 相同，n 段需 O(n+1) 次精确运算，另计位长。
pub fn reframe_projection(
    source: &Projection, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<Measured> {
    observe_at(cancel, InputValidation)?;
    let live = borrowed(source, frame, cancel)?;
    observe_at(cancel, ResourceAdmission)?;
    let fixed = control()?.checked_add(outer).ok_or_else(capacity_error)?;
    let ledger = ResourceLedger::new(live, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    execute(source, frame, &ledger, cancel, |_| {}, || {})
}

pub(super) fn execute(
    source: &Projection, frame: LineProjectionFrame<'_>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]), before_commit: impl FnOnce(),
) -> Result<Measured> {
    let result = prepare(source, frame, ledger, cancel, before_freeze).and_then(|owner| {
        let snapshot = ledger.snapshot();
        let cost = LineProjectionCost {
            borrowed_bytes: snapshot.borrowed, peak_controlled_bytes: snapshot.high_water,
            result_allocation_bytes: owner.allocation_bytes(), projected_edge_count: 0,
        };
        before_commit();
        observe_at(cancel, Commit)?;
        let words = owner.finish_for_return().map_err(|(e, _)| e)?;
        Ok((Projection { words, count: source.interval_count() }, cost))
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    source: &Projection, frame: LineProjectionFrame<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedResult<'l, u32>> {
    let admission = cancel_at(ResourceAdmission);
    let constructing = cancel_at(CandidateConstruction);
    observe_at(cancel, ResourceAdmission)?;
    let mut integer_words = [[0; 2]; 4];
    let target = frame_inputs(frame, &mut integer_words);
    let old = source.frame()?;
    let [x, y] = old.origin;
    let [a, b] = old.direction;
    let from = [x, y, a, b].map(Into::into);
    let bits = capacity(source, from, target, cancel)?;
    let width = NaturalCapacity::for_max_bits(bits)?.limb_capacity();
    observe_at(cancel, ResourceAdmission)?;
    let mut numbers = Numbers::new(bits, ledger, cancel).map_err(admission)?;
    observe_at(cancel, InputValidation)?;
    let actual = read_frame(target, &mut numbers)?;
    let original = read_frame(from, &mut numbers)?;
    observe_at(cancel, ResourceAdmission)?;
    let coeff = FieldStorage::<6>::words([width; 6], width)?;
    let mut coefficients = BudgetedScratch::try_allocate_filled(ledger, coeff, 0, cancel).map_err(admission)?;
    observe_at(cancel, InputValidation)?;
    let storage = FieldStorage::from_buffer(coefficients.as_mut_slice(), [width; 6], width)?;
    let map = Change::new(&original, &actual, storage, cancel).map_err(cancel_at(InputValidation))?;
    observe_at(cancel, ResourceAdmission)?;
    let work_size = FieldStorage::<8>::words([width; 8], width)?;
    let mut work = BudgetedScratch::try_allocate_filled(ledger, work_size, 0, cancel).map_err(admission)?;
    observe_at(cancel, CandidateConstruction)?;
    let total = map.encode(source, target, None, width, work.as_mut_slice(), &mut numbers).map_err(constructing)?;
    observe_at(cancel, CandidateConstruction)?;
    let mut buffer = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(total as u64)?)?;
    {
        let mut loan = buffer.loan();
        loan.fill_to(total, 0, cancel).map_err(constructing)?;
        let out = loan.as_mut_slice();
        let written = map.encode(source, target, Some(out), width, work.as_mut_slice(), &mut numbers).map_err(constructing)?;
        require(written == total)?;
        before_freeze(out);
    }
    drop(coefficients);
    let frozen = buffer.freeze(total).map_err(|(e, _)| e)?;
    observe_at(cancel, CandidateValidation)?;
    let output = Output { words: frozen.as_slice(), count: source.interval_count() };
    check::output(source, target, &output, width, work.as_mut_slice(), &mut numbers)
        .map_err(cancel_at(CandidateValidation))?;
    drop(work);
    drop(numbers);
    observe_at(cancel, Commit)?;
    frozen.try_prepare_shared().map_err(|(e, _)| e)
}

fn capacity(
    source: &Projection, old: [RationalInputLimbs<'_>; 4], new: [RationalInputLimbs<'_>; 4],
    cancel: CancellationToken<'_>,
) -> Result<u64> {
    // 平移 ≤3K+1，比例 ≤2K，像的中心 ≤6K+2，根内数 ≤5K。
    // 在实际新帧核二维坐标时中心 ≤8K+3，根内数 ≤7K，另留原语工作余量。
    let words = old.into_iter().chain(new).map(|r| r.numerator.len().max(r.denominator.len())).max().unwrap_or(1);
    let params = (words as u64).checked_mul(32).ok_or_else(capacity_error)?;
    let k = params.max(source.endpoint_bits(cancel)?);
    k.checked_add(1).and_then(|n| n.checked_mul(12)).ok_or_else(capacity_error)
}

pub(super) fn borrowed(
    source: &Projection, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>,
) -> Result<u64> {
    let bytes = source.allocation_bytes().checked_add(size_of::<Projection>() as u64)
        .and_then(|n| n.checked_add(cancel.borrowed_state_bytes() as u64)).ok_or_else(capacity_error)?;
    include_frame(bytes, [span(source.words.as_slice())?, [0; 2], [0; 2]], frame)
}

pub(super) fn control() -> Result<u64> {
    let local = size_of::<(
        [ResourceLedger; 2], [CancellationToken<'_>; 18], [usize; 64], [[usize; 2]; 22], [u32; 12],
        [Result<Measured>; 4], [LineProjectionFrame<'_>; 6], [LineProjectionFrameView<'_>; 6],
        [ProjectedInterval<'_>; 8], [Value<'_>; 16], [Scalar<'_>; 8], [RationalInputLimbs<'_>; 36],
        [RationalRef<'_, '_>; 60], [Change<'_>; 3], [FieldStorage<'_, 8>; 5], [Numbers<'_, '_>; 4],
        [Writer<'_, '_>; 4], [Output<'_>; 5], [PreparedResult<'_, u32>; 4], [BudgetedScratch<'_, u32>; 8],
        [BudgetedBuffer<'_, u32, Building>; 4], [BudgetedBuffer<'_, u32, Frozen>; 4],
    )>() as u64;
    let leaf = cosmos_support_checker::contour_event_numeric_leaf_bytes().ok_or_else(capacity_error)?;
    let shared = shared_result_control_cost::<u32>()?;
    local.checked_add(leaf).and_then(|n| n.checked_add(shared)).ok_or_else(capacity_error)
}
