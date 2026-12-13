//! 原始异宽圆端材料的正则并。每项各取半径，整批只构造一次排列。
mod build;
mod bind;
mod overlay;
mod trace;
pub use trace::{PublishedRoundUnionTrace, RoundBoundarySpan, trace_published_round_union};
pub use trace::{PublishedRoundBooleanTrace, RoundBooleanSpan, RoundBoundarySources, trace_round_batches_boolean};
pub use overlay::{boolean_round_batches, intersect_round_batches_ordinary};
pub use overlay::{PublishedRoundIntersectionTrace, RoundIntersectionCurve, RoundIntersectionPoint, trace_round_batches_intersection};
#[cfg(test)]
mod tests;

use super::{draft::{Draft, Parent}, fixed_control, prepare_positive_blocks};
use crate::algebraic::{PublishedAlgebraicRegion, general::{
    buffer::Buffer, generate::Fragment, geometry::{Geometry, Point, SourceEdge}, numbers::Value,
}};
use crate::error::{cancel_at, capacity_error, observe_at};
use crate::region_boolean::WORKING_SET_LIMIT;
use crate::segment_profile::{RoundSupport, round_counts};
use core::mem::{size_of, size_of_val};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_runtime::{PreparedResult, ResourceLedger};

/// @brief 以每项正直径的一半为精确半径，构造闭支撑与圆盘之和的并集。
/// @pre 同一 P0 坐标系，至多 u32::MAX 项。outer 计门面仍存活的控制。
/// @post 包括零直径在内的所有支撑按原序校验，首错保留原号。成功交付解析边界，
/// 可独立于输入切片读取。借用、候选、检查和冻结共用单次调用的账本。
/// @complexity N 项的校验、父边、分片和局部块规模 O(N)。共同排列按闭盒候选、
/// 真实事件、分量探测及数值位长计费，最坏可有二次规模的交点。
pub fn publish_round_union(
    input: &[RoundSupport], cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedAlgebraicRegion> {
    validate_sizes([input.len(),0], cancel)?;
    let ledger = budget(input, cancel, outer, WORKING_SET_LIMIT)?;
    run(input, cancel, &ledger, || {})
}

/// 每批的原始项数有独立的声明上限。后续才核算实际索引、存储尺寸和资源。
fn validate_sizes(lengths: [usize; 2], cancel: CancellationToken<'_>) -> Result<()> {
    use cosmos_foundation::{Error, ErrorCode};
    observe_at(cancel, ErrorStage::InputValidation)?;
    if lengths.into_iter().any(|n| n > u32::MAX as usize) {
        return Err(Error { code: ErrorCode::InputSizeExceeded, stage: Some(ErrorStage::InputValidation), input_index: None });
    }
    Ok(())
}

fn budget(
    input: &[RoundSupport], cancel: CancellationToken<'_>, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let borrowed = size_of_val(input).checked_add(cancel.borrowed_state_bytes()).ok_or_else(capacity_error)?;
    let fixed = fixed_control(outer)?.checked_add(local_control()).ok_or_else(capacity_error)?;
    ResourceLedger::new(borrowed as u64, fixed, limit, limit)
}

fn local_control() -> u64 {
    // 沿用线网缓冲的排列与局部块控制，另计原始出现、半圆对、校验游标和异宽表。
    size_of::<(
        [RoundSupport; 12], [&[RoundSupport]; 12], [Result<Batch<'_>>; 3],
        [SourceEdge; 8], [Parent; 4], [Point; 16], [Fragment; 4],
        [super::verify::Blocks<'_, '_>; 3], [Result<PreparedResult<'_, u32>>; 4],
        [CancellationToken<'_>; 6], [Result<PublishedAlgebraicRegion>; 4],
        [ResourceLedger; 2], [Result<ResourceLedger>; 2], [i64; 64], [usize; 64],
    )>() as u64
}

fn run(
    input: &[RoundSupport], cancel: CancellationToken<'_>, ledger: &ResourceLedger, before_commit: impl FnOnce(),
) -> Result<PublishedAlgebraicRegion> {
    let count = match round_counts([input, &[]], cancel) {
        Ok([0, _]) => return super::execute_empty(cancel, ledger, before_commit),
        Ok([n, _]) => n,
        Err(error) => { ledger.seal()?; return Err(error); }
    };
    let result = prepare(input, count, cancel, ledger).and_then(|ready| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        ready.finish_for_return().map(PublishedAlgebraicRegion::from_general).map_err(|(e, _)| e)
    });
    if result.is_err() { ledger.seal()?; }
    result
}

/// 每个正直径出现对应一对半径值。父边仅含直段、归一方向后的弧和整圆的两半。
struct Batch<'l> {
    draft: Draft<'l>,
    radii: Buffer<'l, [Value; 2]>,
}

fn prepare<'l>(
    input: &[RoundSupport], count: usize, cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<PreparedResult<'l, u32>> {
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let mut g = Geometry::new(ledger, cancel).map_err(construct)?;
    let blocks = bound_blocks(&mut g, [input, &[]], count, ledger)?;
    prepare_positive_blocks(&mut g, &blocks, ledger, cancel)
}

/// 只把核验完毕的真实面积块交给排列。左右原号按输入顺序连续编号，不复制输入。
fn bound_blocks<'l>(
    g: &mut Geometry<'l, '_>, inputs: [&[RoundSupport]; 2], count: usize, ledger: &'l ResourceLedger,
) -> Result<super::super::generate::Fragments<'l>> {
    let batch = build::stage(g, inputs, count, ledger)
        .map_err(cancel_at(ErrorStage::CandidateConstruction))?;
    bind::check(g, inputs, &batch).map_err(cancel_at(ErrorStage::CandidateValidation))?;
    Ok(batch.draft.blocks)
}
