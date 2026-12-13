//! 两批原始材料共用一次完整排列。保留同侧相交与重叠，沿原始出现的侧别分别累计绕数。
mod origins;
pub use origins::{PublishedRoundIntersectionTrace, RoundIntersectionCurve, RoundIntersectionPoint, trace_round_batches_intersection};
#[cfg(test)]
mod tests;

use super::{CancellationToken, Geometry, PublishedAlgebraicRegion, ResourceLedger, Result, RoundSupport,
    WORKING_SET_LIMIT, bound_blocks, local_control, round_counts};
use crate::algebraic::{PublishedErosion, general::{
    boolean::{self, ordinary}, erosion::{self, Pending}, events::Arrangement, generate::Fragments,
}};
use crate::error::{cancel_at, capacity_error, observe_at, require};
use crate::round_segment_clearance::borrowed_bytes;
use core::mem::size_of;
use cosmos_foundation::ErrorStage;
use cosmos_intersection::MaterialBooleanOperation as Op;

/// @brief 左右两批正向块分别取并，按请求取二维正则结果。左减右保留原有序角色。
/// @pre 每侧至多 u32::MAX 项，原号按左右拼接，outer 为门面控制。
/// @post 按全部支撑验证输入，输出独立持有解析边界，空材料合法。
/// @complexity 按实际闭盒候选、交点、分量射线和数值位长计费，真实输出可能二次。
/// @thread_safety 两切片可重叠，只读至本次调用结束。失败或取消无部分返回。
pub fn boolean_round_batches(
    inputs: [&[RoundSupport]; 2], op: Op, cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedAlgebraicRegion> {
    evaluate(inputs, Some(op), cancel, outer).map(|result| result.area)
}

/// 同一输入域的普通交。低维部分另按实际顶点、原子、经过和冻结幅值计费。
/// 面、余线和孤点共用工作账与一次提交前取消观察，返回后三份载荷独立持有。
pub fn intersect_round_batches_ordinary(
    inputs: [&[RoundSupport]; 2], cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedErosion> {
    evaluate(inputs, None, cancel, outer)
}

// Some 标识二维正则运算。None 只标识普通交，无法把差或并误当作低维交集的面积。
fn evaluate(
    inputs: [&[RoundSupport]; 2], regular: Option<Op>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedErosion> {
    super::validate_sizes(inputs.map(<[RoundSupport]>::len), cancel)?;
    let ledger = budget(inputs, cancel, outer, WORKING_SET_LIMIT)?;
    execute(inputs, regular, cancel, &ledger, || {})
}

pub(super) fn budget(
    inputs: [&[RoundSupport]; 2], cancel: CancellationToken<'_>, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let borrowed = borrowed_bytes(inputs)?.checked_add(cancel.borrowed_state_bytes() as u64)
        .ok_or_else(capacity_error)?;
    // 通用排列控制只计一次。额外计线网和圆端块控制、两切片迭代以及跨侧切口。
    let extra = size_of::<(
        [[&[RoundSupport]; 2]; 12], [Option<Op>; 6], [Op; 4], [usize; 64],
        [Result<PublishedErosion>; 4], [Result<Fragments<'_>>; 3], [[i64; 2]; 8],
        [CancellationToken<'_>; 6], [Result<Pending<'_>>; 3],
    )>() as u64;
    let fixed = [super::super::wire_control(), local_control(), extra].into_iter()
        .try_fold(ordinary::control(outer)?, |n,x| n.checked_add(x).ok_or_else(capacity_error))?;
    ResourceLedger::new(borrowed, fixed, limit, limit)
}

fn execute(
    inputs: [&[RoundSupport]; 2], regular: Option<Op>, cancel: CancellationToken<'_>,
    ledger: &ResourceLedger, before_commit: impl FnOnce(),
) -> Result<PublishedErosion> {
    let result = prepare(inputs, regular, cancel, ledger).and_then(|pending| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        erosion::finish(pending, ledger)
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    inputs: [&[RoundSupport]; 2], regular: Option<Op>, cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<Pending<'l>> {
    let result = with_overlay(inputs,regular,cancel,ledger,|g,f,a,coverage,split| {
        if regular.is_some() {
            let area = boolean::prepare_area(g,f,a,coverage,ledger)
                .map_err(cancel_at(ErrorStage::CandidateConstruction))?;
            Ok([area,None,None])
        } else {
            ordinary::collect(g,f,a,coverage,split,ledger)
        }
    })?;
    Ok(result.unwrap_or([None,None,None]))
}

/// 仅在双方已校验且结果不能由空集律直接确定时，交给同次排列的消费者。
pub(super) fn with_overlay<'l,T>(
    inputs: [&[RoundSupport]; 2], regular: Option<Op>, cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
    consume: impl FnOnce(&mut Geometry<'l,'_>, &Fragments<'l>, &Arrangement<'l>,
        &crate::algebraic::general::topology::Coverage<'l,2>, usize) -> Result<T>,
) -> Result<Option<T>> {
    let [left, right] = round_counts(inputs, cancel)?;
    let count = left.checked_add(right).ok_or_else(capacity_error)?;
    if count == 0 || ((left == 0 || right == 0) && matches!(regular, None | Some(Op::Intersection)))
        || (left == 0 && matches!(regular, Some(Op::Difference))) {
        return Ok(None);
    }
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let mut g = Geometry::new(ledger, cancel).map_err(construct)?;
    let f = bound_blocks(&mut g, inputs, count, ledger)?;
    let cut = inputs[0].len();
    let split = f.pieces.as_slice().partition_point(|p| p.source < cut);
    let limits = check_split(&f, cut, split, cancel)?;
    // 一侧仍可能有内部交点和共边。不能使用已发布规范边界的跨侧专用分割。
    let a = Arrangement::construct(&mut g, &f, ledger).map_err(construct)?;
    let op = regular.unwrap_or(Op::Intersection);
    let coverage = boolean::pair_coverage(&mut g, &f, &a, split, limits, op, ledger)?;
    consume(&mut g,&f,&a,&coverage,split).map(Some)
}

/// 每个块和全部子片已由原始支撑逐项核对。按实际块区间核查左右切口，
/// 防止原号因零直径跳过、整圆多块或一条原边的细分而错位。
fn check_split(
    f: &Fragments<'_>, cut: usize, split: usize, cancel: CancellationToken<'_>,
) -> Result<[i64; 2]> {
    let mut limits = [0i64; 2];
    require(split <= f.pieces.len())?;
    for block in f.blocks.as_slice() {
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        let right = block.source >= cut;
        let [begin,end] = block.range;
        require(if right { begin >= split } else { end <= split })?;
        let n = &mut limits[usize::from(right)];
        *n = n.checked_add(1).ok_or_else(capacity_error)?;
    }
    Ok(limits)
}
