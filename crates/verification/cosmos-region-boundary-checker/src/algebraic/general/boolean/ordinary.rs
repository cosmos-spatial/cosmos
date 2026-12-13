//! 已发布闭材料的分维普通交。同一嵌入的扇区决定成员，来源经过单独核验低维部分。
mod strata;
#[cfg(test)]
mod tests;

use super::{AlgebraicOperands, Geometry, Input, MaterialBooleanOperation, fixed_control, prepare_area, source, with_overlay};
use crate::algebraic::general::erosion::{self, Pending, PublishedErosion};
use crate::error::{cancel_at, capacity_error, observe_at};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_memory::SharedBuffer;
use cosmos_runtime::{BudgetedScratch, ResourceLedger, three_shared_results_control_cost, two_shared_results_control_cost};

/// @brief 取两份同坐标系已发布材料的普通交。沿用三份自持几何的联合交付。
/// @post 面积等于二维正则交。余曲段的开部在面积之外，孤点不在任一正维部分中。
/// @complexity 在共同排列和正则面积之外，按实际原子、经过、顶点与数值字数线性处理。
/// @thread_safety 输入在同一次调用期间只读，独占暂存。失败、取消均不部分交付。
pub fn intersect_ordinary_algebraic(
    pair: AlgebraicOperands<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedErosion> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let inputs = pair.inputs();
    let ledger = budget(inputs, cancel, outer, WORKING_SET_LIMIT)?;
    execute(inputs, cancel, &ledger, || {})
}

fn budget(
    inputs: [Input<'_>; 2], cancel: CancellationToken<'_>, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let borrowed = Input::borrowed(inputs)?.checked_add(cancel.borrowed_state_bytes() as u64)
        .ok_or_else(capacity_error)?;
    ResourceLedger::new(borrowed, control(outer)?, limit, limit)
}

pub(in crate::algebraic::general) fn control(outer: u64) -> Result<u64> {
    // 在正则布尔控制以外，三份冻结载荷可能同时存活。各表按实际申请另计。
    let extra = size_of::<(
        [AlgebraicOperands<'_>; 3], [[Input<'_>; 2]; 6], [Pending<'_>; 6],
        [Result<PublishedErosion>; 5], [[Option<SharedBuffer<u32>>; 3]; 4],
        [Result<ResourceLedger>; 2], [ResourceLedger; 2], [CancellationToken<'_>; 8],
        [BudgetedScratch<'_, bool>; 6], [BudgetedScratch<'_, u8>; 5],
        [super::Buffer<'_, [usize; 2]>; 5], [super::Buffer<'_, u32>; 12],
        [usize; 96], [[i64; 2]; 12], [u32; 56],
    )>() as u64;
    let fixed = [extra, two_shared_results_control_cost::<u32>()?, three_shared_results_control_cost::<u32>()?]
        .into_iter().try_fold(fixed_control(outer)?, |n,x| n.checked_add(x).ok_or_else(capacity_error))?;
    Ok(fixed)
}

fn execute(
    inputs: [Input<'_>; 2], cancel: CancellationToken<'_>, ledger: &ResourceLedger,
    before_commit: impl FnOnce(),
) -> Result<PublishedErosion> {
    let result = prepare(inputs, cancel, ledger).and_then(|pending| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        erosion::finish(pending, ledger)
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    inputs: [Input<'_>; 2], cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<Pending<'l>> {
    if inputs.iter().any(|x| x.len() == 0) { return Ok([None, None, None]); }
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let mut g = Geometry::new(ledger, cancel).map_err(construct)?;
    let (fragments, split) = source::stage(&mut g, inputs, ledger).map_err(construct)?;
    with_overlay(&mut g, &fragments, split, inputs, MaterialBooleanOperation::Intersection, ledger,
        |g, f, a, coverage, ledger| collect(g, f, a, coverage, split, ledger))
}

/// 在已经核验的共同排列上完成分维提取。两侧正绕数表示有材料，允许同侧正向块重叠。
pub(in crate::algebraic::general) fn collect<'l>(
    g: &mut Geometry<'l, '_>, f: &super::super::generate::Fragments<'l>, a: &super::Arrangement<'l>,
    coverage: &super::Coverage<'l, 2>, split: usize, ledger: &'l ResourceLedger,
) -> Result<Pending<'l>> {
    collect_with(g,f,a,coverage,split,ledger,|_,_| Ok(())).map(|(pending,())| pending)
}

/// 入选曲段和孤点顺序已与实际冻结几何一一核对。附带信息仅能读取这两份选择，
/// 不能改变选择、重排几何或绕开同账的最终交付。
pub(in crate::algebraic::general) fn collect_with<'l,T>(
    g: &mut Geometry<'l, '_>, f: &super::super::generate::Fragments<'l>, a: &super::Arrangement<'l>,
    coverage: &super::Coverage<'l, 2>, split: usize, ledger: &'l ResourceLedger,
    consume: impl FnOnce(&[bool],&[bool]) -> Result<T>,
) -> Result<(Pending<'l>,T)> {
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let cancel = g.eval.cancel;
    let area = prepare_area(g, f, a, coverage, ledger).map_err(construct)?;
    let selected = strata::select(a, coverage, ledger, cancel).map_err(construct)?;
    strata::verify(a, coverage, split, &selected, ledger, cancel).map_err(validate)?;
    let [curves, points] = erosion::freeze_contacts(
        g, a, f, selected.curves.as_slice(), selected.points.as_slice(), ledger,
    ).map_err(construct)?;
    let extra = consume(selected.curves.as_slice(), selected.points.as_slice())?;
    Ok(([area, curves, points],extra))
}
