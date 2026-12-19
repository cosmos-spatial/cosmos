//! 同一工作账贯穿帧校验、逐片投影、冻结核验和唯一结果移交。
use super::{
    PublishedAlgebraicProjection, candidate::{self,Span,Table}, check, encoding, result::Directory,
    super::{AlgebraicDistanceSource as Source, Arena, Scalar, borrowed},
};
use crate::{
    LineProjectionCost, LineProjectionFrame, PublishedAlgebraicRegion,
    error::{cancel_at, capacity_error, observe_at}, publication::line_projection::{frame_inputs,validate_frame},
    region_boolean::WORKING_SET_LIMIT,
};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken,ErrorStage,Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_memory::{Building,Frozen};
use cosmos_region_boundary::{line_frame::{Frame, Piece}, line_projection};
use cosmos_runtime::{BudgetedBuffer,BudgetedScratch,PreparedResult,ResourceLedger};

/// 同时覆盖几何借读、局部根式算术、帧验证和发布的固定控制。取消状态按实际借用另计。
pub(super) fn fixed(outer: u64) -> Result<u64> {
    let local = size_of::<(
        [Result<PublishedAlgebraicProjection>;4], [LineProjectionCost;6], [Directory<'_>;5],
        [super::AlgebraicProjectedScalar<'_>;8], [Table<'_>;4], [Span;16],
        [BudgetedScratch<'_,Span>;6], [BudgetedScratch<'_,usize>;6], [BudgetedScratch<'_,u32>;8],
        [BudgetedBuffer<'_,u32,Building>;4], [BudgetedBuffer<'_,u32,Frozen>;4],
        [PreparedResult<'_,u32>;4], [ResourceLedger;3], [borrowed::Spans;2],
        [LineProjectionFrame<'_>;6], [RationalInputLimbs<'_>;36], [cosmos_numeric::RationalRef<'_,'_>;12],
        [CancellationToken<'_>;20], [usize;140], [&[u32];60], [u32;96],
    )>() as u64;
    [super::super::super::controls()?,super::super::arithmetic_control(),local]
        .into_iter().try_fold(outer, |a,n| a.checked_add(n).ok_or_else(capacity_error))
}

/// 输入只借用到本次同步返回。同主的两端点或同一份投影作两个操作数时，冻结分配只计一次。
pub(super) fn borrowed_results(
    first: &PublishedAlgebraicProjection, second: Option<&PublishedAlgebraicProjection>, cancel: CancellationToken<'_>,
) -> Result<u64> {
    let mut bytes = cancel.borrowed_state_bytes() as u64;
    for owner in [Some(first),second.filter(|other| !core::ptr::eq(*other,first))].into_iter().flatten() {
        bytes = bytes.checked_add(owner.allocation_bytes())
            .and_then(|n| n.checked_add(size_of::<PublishedAlgebraicProjection>() as u64))
            .ok_or_else(capacity_error)?;
    }
    Ok(bytes)
}

/// 两份已核投影只有在四个有理分量各自等值时才可直接共用同一参数轴。
pub(super) fn common_frame<'a>(
    inputs: [&'a PublishedAlgebraicProjection;2], cancel: CancellationToken<'_>,
) -> Result<[RationalInputLimbs<'a>;4]> {
    use cosmos_foundation::{Error,ErrorCode,ErrorStage::InputValidation};
    observe_at(cancel,InputValidation)?;
    let frame = inputs[0].frame()?.inputs();
    if !check::same_frame(frame,inputs[1].frame()?,cancel).map_err(cancel_at(InputValidation))? {
        return Err(Error { code:ErrorCode::ContractMismatch, stage:Some(InputValidation), input_index:None });
    }
    Ok(frame)
}

pub(super) fn budget(
    source: Source<'_>, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    observe_at(cancel,ErrorStage::InputValidation)?;
    let bytes = borrowed::projection_bytes(source,frame.borrowed_limbs())?
        .checked_add(cancel.borrowed_state_bytes() as u64).ok_or_else(capacity_error)?;
    observe_at(cancel,ErrorStage::ResourceAdmission)?;
    // 逐片传递的帧和边片仅用于投影与截面。比较、换帧等消费者只复用 fixed。
    let local = size_of::<([Frame<Scalar>;6],[Piece<Scalar>;6])>() as u64;
    let control = fixed(outer)?.checked_add(local).ok_or_else(capacity_error)?;
    ResourceLedger::new(bytes,control,limit,limit)
}

/// @brief 在有理帧上生成代数闭区域的精确参数集。读取全部真实边界片，保留高次端点。
/// @pre 已发布区域，方向非零且幅值规范。outer 计入调用方控制和包装差额。
/// @post 冻结验证完毕后返回自持区间集与同次实际费用。失败及取消无部分结果。
/// @complexity E 个实际片时 O(E log(E+1)) 次比较，核验线性次读取。算术按位长和根式展开计。
/// @thread_safety 只读输入。每次调用独有工作区，不保留活动节点索引。
pub fn project_published_algebraic_region(
    region: &PublishedAlgebraicRegion, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<(PublishedAlgebraicProjection,LineProjectionCost)> {
    let source = Source::Region(region);
    let ledger = budget(source,frame,cancel,outer,WORKING_SET_LIMIT)?;
    execute(source,frame,&ledger,cancel,|_,_,_| {},|_| {},|| {})
}

/// @brief 取代数分维结果及分项的完整参数像，不改变原报告的发布状态。
/// @pre 只接受代数分维报告及余部、独立代数点和闭线段、空的凸内缩结果。
/// @post 按实际闭支撑取并，计入所有二维边界片和一维曲段。独立点不计为边。
/// @complexity N 个片和点合计 O(N log(N+1)) 次比较，另计实际位长、消元和字数。
/// @thread_safety 同步只读。外层已移交真实借用，取消、判定或冻结失败无部分交付。
pub fn project_parts(
    source: Source<'_>, frame: LineProjectionFrame<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<(PublishedAlgebraicProjection,LineProjectionCost)> {
    observe_at(cancel,ErrorStage::InputValidation)?;
    if !matches!(source, Source::Inset(..) | Source::OrdinaryIntersection(..)
        | Source::WireIntersection(..) | Source::Curves(_) | Source::IsolatedPoints(_)
        | Source::Point(_) | Source::Segment(_) | Source::Empty) {
        return Err(cosmos_foundation::Error {
            code: cosmos_foundation::ErrorCode::ContractMismatch,
            stage: Some(ErrorStage::InputValidation), input_index: None,
        });
    }
    let local = size_of::<([Source<'_>;8], [super::super::Feature;4], [usize;16])>() as u64;
    let outer = outer.checked_add(local).ok_or_else(capacity_error)?;
    let ledger = budget(source,frame,cancel,outer,WORKING_SET_LIMIT)?;
    execute(source,frame,&ledger,cancel,|_,_,_| {},|_| {},|| {})
}

pub(super) fn execute(
    source: Source<'_>, frame: LineProjectionFrame<'_>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_check: impl FnOnce(&mut [usize], &mut [Span], &mut [Span]),
    before_freeze: impl FnOnce(&mut [u32]), before_commit: impl FnOnce(),
) -> Result<(PublishedAlgebraicProjection,LineProjectionCost)> {
    let prepared = prepare(source,frame,ledger,cancel,before_check,before_freeze);
    finish(ledger,cancel,prepared,before_commit)
}

/// 只有通过各自语义核验的冻结对象可在此移交。集合运算不重新投影原边。
pub(super) fn finish(
    ledger: &ResourceLedger, cancel: CancellationToken<'_>, prepared: Result<(PreparedResult<'_,u32>,usize)>,
    before_commit: impl FnOnce(),
) -> Result<(PublishedAlgebraicProjection,LineProjectionCost)> {
    let result = prepared.and_then(|(owner,projected_edge_count)| {
        let state = ledger.snapshot();
        let cost = LineProjectionCost {
            borrowed_bytes: state.borrowed, peak_controlled_bytes: state.high_water,
            result_allocation_bytes: owner.allocation_bytes(), projected_edge_count,
        };
        before_commit();
        observe_at(cancel,ErrorStage::Commit)?;
        let words = owner.finish_for_return().map_err(|(e,_)|e)?;
        Ok((PublishedAlgebraicProjection(words),cost))
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    source: Source<'_>, frame: LineProjectionFrame<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_check: impl FnOnce(&mut [usize], &mut [Span], &mut [Span]), before_freeze: impl FnOnce(&mut [u32]),
) -> Result<(PreparedResult<'l,u32>,usize)> {
    let mut digits = [[0;2];4];
    let frame = frame_inputs(frame,&mut digits);
    observe_at(cancel,ErrorStage::InputValidation)?;
    validate_frame(frame,ledger,cancel)?;
    let construction = cancel_at(ErrorStage::CandidateConstruction);
    observe_at(cancel,ErrorStage::CandidateConstruction)?;
    let mut w = Arena::new(ledger,cancel).map_err(construction)?;
    let mut table = candidate::collect(&mut w,source,frame).map_err(construction)?;
    let packed = &table.packed;
    let mut union = line_projection::coalesce(
        packed.spans.as_slice(),&mut table.order,ledger,cancel,
        |a,b| a.compare(b,packed.words(),&mut w),
    ).map_err(construction)?;
    before_check(table.order.as_mut_slice(),table.packed.spans.as_mut_slice(),union.as_mut_slice());
    let frozen = encoding::freeze(&mut w,frame,union.as_slice(),|s| table.packed.records(s),before_freeze)
        .map_err(construction)?;
    drop(w);
    observe_at(cancel,ErrorStage::CandidateValidation)?;
    let validation = cancel_at(ErrorStage::CandidateValidation);
    let mut scratch = Arena::new(ledger,cancel).map_err(validation)?;
    let edges = check::verify(&mut scratch,source,frame,&table,union.as_slice(),frozen.as_slice()).map_err(validation)?;
    drop((scratch,table,union));
    observe_at(cancel,ErrorStage::Commit)?;
    let result = frozen.try_prepare_shared().map_err(|(e,_)|e)?;
    Ok((result,edges))
}
