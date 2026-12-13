//! 多份真材料在同一次精确排列上依次加、交、减或翻转。
#[cfg(test)]
mod tests;

use super::{
    Arrangement, Geometry, Input, PublishedAlgebraicRegion, WORKING_SET_LIMIT, budget, check, finish, layers, prepare_area,
};
use crate::algebraic::general::topology::ordered;
use crate::error::{cancel_at, observe_at, rejected, require};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_intersection::MaterialBooleanOperation as Operation;
use cosmos_runtime::{BudgetedScratch, PreparedResult, ResourceLedger};

/// @brief 一次建立全部已发布输入的细分，最终只交付一份正则闭材料。
/// @pre 稳定可重放的原序只读投影，含位置零的并入种子，input_bytes 计实际借用切片，
/// outer 覆盖调用方保留的固定控制。每个位置均为已发布且使用同一坐标的真材料。
/// @post 不在中间步骤转换精度或交付临时区域。空材料也是操作数，交空后仍可再次并入。
/// @complexity 常规分组 O(N log(N+1))，紧预算借用计量沿用 budget。有序求值按实际
/// 边、经过、两轴锚点和真实翻转位置计，详见 topology::coverage::ordered。
/// @thread_safety 同步只读。预算、取消及核验失败不移交任何部分。
pub fn evaluate_published_mixed_chain<'a>(
    items: impl ExactSizeIterator<Item = (Operation, Input<'a>)> + Clone,
    cancel: CancellationToken<'_>, input_bytes: u64, outer: u64,
) -> Result<PublishedAlgebraicRegion> {
    let ledger = admit(items.clone(), cancel, input_bytes, outer, WORKING_SET_LIMIT)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    execute(items, cancel, &ledger, || {})
}

pub(super) fn admit<'a>(
    items: impl ExactSizeIterator<Item = (Operation, Input<'a>)> + Clone,
    cancel: CancellationToken<'_>, input_bytes: u64, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    require(items.len() != 0 && items.clone().next().is_some_and(|(op, _)| op == Operation::Union))?;
    budget::budget(items.map(|(_, v)| v), cancel, input_bytes, ordered::control(outer)?, limit)
}

fn execute<'a>(
    items: impl ExactSizeIterator<Item = (Operation, Input<'a>)> + Clone,
    cancel: CancellationToken<'_>, ledger: &ResourceLedger, before_commit: impl FnOnce(),
) -> Result<PublishedAlgebraicRegion> {
    finish(prepare(items, cancel, ledger), cancel, ledger, before_commit)
}

fn prepare<'a, 'l>(
    items: impl ExactSizeIterator<Item = (Operation, Input<'a>)> + Clone,
    cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<Option<PreparedResult<'l, u32>>> {
    with_chain(items, cancel, ledger, false, |g, f, a, cover, _| prepare_area(g, f, a, cover, ledger))
}

type Extra<'l, 'a> = (super::Directory<'l, 'a>, BudgetedScratch<'l, Operation>, ordered::Writes<'l>);

/// 只有追溯需要保留已核原序、实际来源目录和每周期最后一次强制位置。
pub(super) fn with_chain<'a, 'l, T>(
    items: impl ExactSizeIterator<Item = (Operation, Input<'a>)> + Clone,
    cancel: CancellationToken<'_>, ledger: &'l ResourceLedger, trace: bool,
    consume: impl FnOnce(&mut Geometry<'l, '_>, &super::Fragments<'l>, &Arrangement<'l>, &super::Coverage<'l, 2>,
        Option<Extra<'l, 'a>>) -> Result<Option<T>>,
) -> Result<Option<T>> {
    use ErrorStage::{CandidateConstruction as Build, CandidateValidation as Check};
    let inputs = items.clone().map(|(_, input)| input);
    let (groups, roles) = layers::group(inputs, cancel, ledger).map_err(cancel_at(Build))?;
    // 从假开始，全部操作数均为空时任何指令都不会引入材料。
    if groups.as_slice().last().ok_or_else(rejected)?.end == 0 { return Ok(None); }
    let mut ops = BudgetedScratch::try_allocate(ledger, items.len())?;
    for (op, _) in items.clone() {
        observe_at(cancel, Build)?;
        ops.push(op)?;
    }
    let mut ends = BudgetedScratch::try_allocate(ledger, groups.as_slice().len())?;
    for group in groups.as_slice() {
        observe_at(cancel, Build)?;
        ends.push(group.end)?;
    }
    let mut original = items;
    for &op in ops.as_slice() {
        observe_at(cancel, Check)?;
        require(original.next().is_some_and(|(actual, _)| op == actual))?;
    }
    require(original.next().is_none() && ops.as_slice().len() == roles.as_slice().len())?;
    let mut base = 0;
    for (index, group) in groups.as_slice().iter().enumerate() {
        observe_at(cancel, Check)?;
        let end = ends.as_slice()[index];
        require(end.checked_sub(base) == Some(group.input.len()))?;
        base = end;
    }
    let mut g = Geometry::new(ledger, cancel).map_err(cancel_at(Build))?;
    let f = layers::stage(&mut g, groups.as_slice(), ledger).map_err(cancel_at(Build))?;
    layers::bind(&mut g, &f, groups.as_slice()).map_err(cancel_at(Check))?;
    let retained = trace.then_some(groups);
    let a = Arrangement::construct(&mut g, &f, ledger).map_err(cancel_at(Build))?;
    check::embedding(&mut g, &f, &a, ledger).map_err(cancel_at(Check))?;
    let (coverage, writes) = ordered::build(&mut g, &f, &a, ledger, ops.as_slice(), roles.as_slice(),
        ends.as_slice(), trace)?;
    drop(ends);
    let extra = retained.zip(writes).map(|(groups, w)| ((groups, roles), ops, w));
    consume(&mut g, &f, &a, &coverage, extra).map_err(cancel_at(Build))
}
