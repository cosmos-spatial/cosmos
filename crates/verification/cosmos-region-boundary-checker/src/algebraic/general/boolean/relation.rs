//! 已发布普通与代数材料的有序位置关系，共用一次双侧精确排列。
mod matrix;
mod verify;
#[cfg(test)]
mod tests;

pub use matrix::RegionRelation;
use matrix::classify;
use verify::verify;
use super::{Geometry, Input, MaterialBooleanOperation, WORKING_SET_LIMIT, fixed_control, source, with_overlay};
use crate::error::{cancel_at, capacity_error, observe_at};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_region_boundary::RegionIntersectionDimension as D;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// @brief 已发布二维正则闭材料的九格关系。左行为首个输入，右列为第二个输入。
/// @pre 两个操作数在同一精确坐标系内，outer 覆盖调用方的额外受控槽。
/// @post 内联交付全部位置组合的最高维。空区域有效，失败不交付部分结论。
/// @complexity 双侧共同排列后，增加 O(V+E+P) 时间和 O(V+E) 暂存，分别计实际顶点、原子与经过。
/// @thread_safety 输入仅在调用期间只读。独占工作账，取消或容量不足时归还全部暂存。
pub fn relate_published_regions(
    inputs: [Input<'_>; 2], cancel: CancellationToken<'_>, outer: u64,
) -> Result<RegionRelation> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = budget(inputs, cancel, outer, WORKING_SET_LIMIT)?;
    execute(inputs, cancel, &ledger, || {})
}

fn budget(
    inputs: [Input<'_>; 2], cancel: CancellationToken<'_>, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let borrowed = Input::borrowed(inputs)?.checked_add(cancel.borrowed_state_bytes() as u64)
        .ok_or_else(capacity_error)?;
    let fixed = fixed_control(outer)?.checked_add(extra_control()).ok_or_else(capacity_error)?;
    ResourceLedger::new(borrowed, fixed, limit, limit)
}

pub(in crate::algebraic::general) fn extra_control() -> u64 {
    size_of::<(
        [[Input<'_>; 2]; 6], [CancellationToken<'_>; 8], [Result<RegionRelation>; 8],
        [RegionRelation; 6], [Result<ResourceLedger>; 2], [ResourceLedger; 2],
        [BudgetedScratch<'_, u8>; 6], [[i64; 2]; 10], [usize; 80], [u8; 32], [D; 18],
    )>() as u64
}

fn execute(
    inputs: [Input<'_>; 2], cancel: CancellationToken<'_>, ledger: &ResourceLedger,
    before_commit: impl FnOnce(),
) -> Result<RegionRelation> {
    let result = prepare(inputs, cancel, ledger).and_then(|relation| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        Ok(relation)
    });
    ledger.seal()?;
    result
}

pub(in crate::algebraic::general) fn prepare<'l>(
    inputs: [Input<'_>; 2], cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<RegionRelation> {
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let mut g = Geometry::new(ledger, cancel).map_err(construct)?;
    let (fragments, split) = source::stage(&mut g, inputs, ledger).map_err(construct)?;
    // 即使普通交为空，另一侧的内部和边界仍须参与关系查询。
    with_overlay(&mut g, &fragments, split, inputs, MaterialBooleanOperation::Intersection, ledger,
        |_, _, a, coverage, ledger| {
            let relation = classify(a, coverage, cancel).map_err(construct)?;
            verify(a, coverage, split, relation, ledger, cancel).map_err(validate)?;
            Ok(relation)
        })
}
