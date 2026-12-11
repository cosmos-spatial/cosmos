use super::{WORKING_SET_LIMIT, raw};
use crate::{
    PublishedRegion,
    error::{cancel_at, observe},
    publication::PreparedRegion,
};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_intersection::FillRule::NonZero;
use cosmos_region_boundary::polygon_sum::Vertex;
use cosmos_runtime::ResourceLedger;
use cosmos_triangulation_checker::CdtInput;

mod adapt;
mod blocks;
mod control;
mod draft;
mod original;
pub(crate) use draft::CheckedConvexSum;

/// @brief 已验证的两份 P0 线段材料的 Minkowski 集合和。None 表示空材料。
/// @pre 每个非空输入是一个简单外环与零或多个严格内孔。两环方向可任意。
/// @post 无网格量化。成品可含超 P0 的生成整点及任意可表示的有理交点，独立于两输入。
/// @complexity 分解依生效孔与实际网格，凸块对按真实总边量、候选对、排列与数字位长计费。
/// @thread_safety 同一工作集及最后一次取消，清理全部暂存后才移交。
pub fn polygon_minkowski_sum(
    inputs: [Option<CdtInput<'_>>; 2],
    cancel: CancellationToken<'_>,
    outer: u64,
) -> Result<PublishedRegion> {
    let input_stage = cancel_at(ErrorStage::InputValidation);
    observe(cancel).map_err(input_stage)?;
    let mut counts = [0, 0];
    for (i, input) in inputs.iter().enumerate() {
        if let Some(input) = input {
            counts[i] = input.count(cancel).map_err(input_stage)?;
        }
    }
    let admission = cancel_at(ErrorStage::ResourceAdmission);
    let borrowed = control::borrowed(inputs, cancel, outer)?;
    observe(cancel).map_err(admission)?;
    let ledger = ResourceLedger::new(
        borrowed,
        control::fixed(outer)?,
        WORKING_SET_LIMIT,
        WORKING_SET_LIMIT,
    )?;
    run(inputs, counts, &ledger, cancel, || {})
}

fn run(
    inputs: [Option<CdtInput<'_>>; 2],
    counts: [usize; 2],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<PublishedRegion> {
    let result = prepare(inputs, counts, ledger, cancel).and_then(|prepared| {
        before_commit();
        prepared
            .finish(cancel)
            .map_err(cancel_at(ErrorStage::Commit))
    });
    if result.is_err() {
        ledger.seal()?;
    }
    result
}

fn prepare<'l>(
    inputs: [Option<CdtInput<'_>>; 2],
    counts: [usize; 2],
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<PreparedRegion<'l>> {
    let input_stage = cancel_at(ErrorStage::InputValidation);
    let [a, b] = inputs.map(|input| {
        input
            .map(|input| blocks::extent(input.outer, cancel))
            .transpose()
    });
    let [a, b] = [a.map_err(input_stage)?, b.map_err(input_stage)?];
    let blocks = [
        blocks::certify(inputs[0], counts[0], b, ledger, cancel)?,
        blocks::certify(inputs[1], counts[1], a, ledger, cancel)?,
    ];
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let draft = draft::Draft::build(&blocks, ledger, cancel)
        .map_err(construct)?
        .verify(&blocks, cancel)
        .map_err(cancel_at(ErrorStage::CandidateValidation))?;
    drop(blocks);
    let (vertices, ends) = draft.rings();
    if ends.is_empty() {
        return crate::publication::prepare_empty_region(ledger, cancel).map_err(construct);
    }
    if let Some(convex) = draft.single_convex_sum() {
        return crate::publication::convex_sum::prepare(&convex, ledger, cancel, |_| {})
            .map_err(construct);
    }
    adapt::with_lines(vertices, ends, ledger, cancel, |contours, widths| {
        raw::prepare_accounted_filled_contours(
            contours,
            vertices.len(),
            widths,
            NonZero,
            ledger,
            cancel,
        )
    })
    .map_err(construct)
}

#[cfg(test)]
mod tests;
