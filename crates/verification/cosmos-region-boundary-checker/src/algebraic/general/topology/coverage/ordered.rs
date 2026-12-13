//! 已签发真边上的有序成员函数，只供混合布尔链提取最终材料。
mod audit;
mod compose;
mod incidence;
mod produce;
mod verify;
#[cfg(test)]
pub(in crate::algebraic::general) mod tests;

use super::Coverage;
use super::super::{absolute, components, rotation::Rotation};
use crate::algebraic::general::{
    buffer::{Buffer, filled}, events::Arrangement, generate::Fragments, geometry::Geometry,
};
use crate::error::{cancel_at, capacity_error, require};
use core::mem::size_of;
use cosmos_foundation::{ErrorStage, Result};
use cosmos_intersection::MaterialBooleanOperation as Operation;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use incidence::Incidence;

const NONE: usize = usize::MAX;

/// 仅在追溯路径保留的本次周期附记。位置已按纵射与末次强制核验。
pub(in crate::algebraic::general) struct Writes<'l>(BudgetedScratch<'l, usize>);

impl Writes<'_> {
    pub(in crate::algebraic::general) fn at(&self, cover: &Coverage<'_, 2>, half: usize) -> Option<usize> {
        let pos = self.0.as_slice()[cover.rotation.cycles.as_slice()[half]];
        (pos != NONE).then_some(pos)
    }
}

/// 在普通批量计量的基础上计入两条路径的表头、队列、查询和根记录控制。
/// 动态载荷仅在实际存活期间入账。锚点列表、树和广度森林分阶段持有。
pub(in crate::algebraic::general) fn control(outer: u64) -> Result<u64> {
    let bytes = size_of::<(
        [Incidence<'_>; 3], [Rotation<'_>; 3], [compose::Composition<'_, '_>; 2],
        [audit::Tally<'_, '_>; 2], [Coverage<'_, 2>; 3],
        [Buffer<'_, [usize; 2]>; 10], [BudgetedScratch<'_, usize>; 18],
        [BudgetedScratch<'_, [i64; 2]>; 6], [BudgetedScratch<'_, Operation>; 3],
        [Result<()>; 24], [cosmos_foundation::CancellationToken<'_>; 16],
        [Operation; 16], [usize; 192], [i64; 24],
    )>() as u64;
    outer.checked_add(bytes).ok_or_else(capacity_error)
}

/// @brief 每个开面折叠种子与有序操作。对偶树从外向内仅更新真正变化的输入。
/// @pre ops、roles 和 ends 来自已核原序与持有者边界，嵌入覆盖全部真实经过。
/// @post 两列为覆盖位置数和成员位，只有第二列参与选边，不再用作两个绕数。
/// 本地核验使用纵射、广度树和最后一次强制赋值，与构造横射、深度树及函数复合相独立。
/// @complexity 关联、对偶和全边检查 O(N+A+P+C)，另计两轴盒候选与实际穿越。
/// 按所有真实位置翻转 K 次计 O((K+C) log(N+1))，不为每个周期存整份指令。
/// @thread_safety 一次同步独占账目。暂存与证据不得逃逸，失败由入口封账。
pub(in crate::algebraic::general) fn build<'l>(
    g: &mut Geometry<'_, '_>, f: &Fragments<'_>, a: &Arrangement<'_>, ledger: &'l ResourceLedger,
    ops: &[Operation], roles: &[usize], ends: &[usize], trace: bool,
) -> Result<(Coverage<'l, 2>, Option<Writes<'l>>)> {
    let cancel = g.eval.cancel;
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    require(ops.first() == Some(&Operation::Union) && ops.len() == roles.len())?;
    i64::try_from(ops.len()).map_err(|_| capacity_error())?;
    let table = Incidence::build(f, a, ends, roles, ledger, cancel).map_err(construct)?;
    table.verify(f, a, ends, roles, cancel).map_err(validate)?;
    let rotation = Rotation::new(g, f, a, ledger).map_err(construct)?;
    rotation.verify(g, f, a, ledger).map_err(validate)?;
    let mut writes = if trace {
        Some(Writes(filled(ledger, rotation.cycle_count, NONE, cancel).map_err(construct)?))
    } else { None };
    let windings = produce::scores(g, f, a, &rotation, &table, ops, ledger,
        writes.as_mut().map(|v| v.0.as_mut_slice())).map_err(construct)?;
    // 非线性成员没有可传播的固定边差。锚点各在其独立遍历中消费并释放。
    let candidate = Coverage { rotation, windings, selection: 0b1100, seeds: Buffer::new(ledger, 0)? };
    verify::check(g, f, a, &candidate, &table, ops, ledger,
        writes.as_ref().map(|v| v.0.as_slice())).map_err(validate)?;
    Ok((candidate, writes))
}
