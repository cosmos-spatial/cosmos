//! 有序链附记。在每个真实行内保存双侧的末次强制位置和共段输入的操作码。
pub(super) mod data;
#[cfg(test)]
mod tests;

use super::*;
use super::super::chain as ordered_chain;
use crate::algebraic::general::topology::ordered::Writes;
use cosmos_intersection::MaterialBooleanOperation as Operation;
pub use data::{PublishedMixedChainTrace, RegionChainSide, RegionChainSource, RegionChainSpan, RegionChainWrite};

#[derive(Clone, Copy)]
pub(super) struct Program<'r, 'l> {
    pub(super) ops: &'r [Operation],
    pub(super) writes: &'r Writes<'l>,
}

impl Program<'_, '_> {
    /// 独立于枚举物理布局的冻结编码。零只用于无强制项。
    pub(super) fn code(self, position: usize) -> Result<u32> {
        Ok(match self.ops.get(position).ok_or_else(rejected)? {
            Operation::Union => 1,
            Operation::Intersection => 2,
            Operation::Difference => 3,
            Operation::SymmetricDifference => 4,
        })
    }

    pub(super) fn assignment(self, cover: &Coverage<'_, 2>, half: usize) -> Result<[u32; 2]> {
        let Some(position) = self.writes.at(cover, half) else { return Ok([0; 2]); };
        Ok([small(position.checked_add(1).ok_or_else(capacity_error)?)?, self.code(position)?])
    }

    /// 由实际公开解码值反查独立确认的周期末项与原始操作，不能仅凭成品位确认赋值。
    pub(super) fn verify_side(
        self, cover: &Coverage<'_, 2>, half: usize, depth: u32, position: u32, code: u32,
    ) -> Result<()> {
        let selected = cover.scores(half)[1] == 1;
        let view = data::side(depth, position, code, selected).ok_or_else(rejected)?;
        let expected = self.writes.at(cover, half);
        require(view.last_write.map(|w| w.input as usize) == expected)?;
        if let Some(w) = view.last_write {
            require(self.ops.get(w.input as usize) == Some(&w.operation))?;
            let clear = matches!(w.operation, Operation::Difference | Operation::Intersection);
            require(view.inverted == (clear == selected))
        } else {
            require(view.inverted == selected)
        }
    }
}

/// @brief 以原始指令顺序追溯混合链成品上的共段边和各侧的赋值。
/// @pre 与有序链相同的只读输入投影及借用，位置零为并入种子。
/// @post 同一真实区域、来源和必要切点一并移交，失败时无部分结果。
/// @complexity 另计每周期一次对数定位、实际成品来源的排序与逐次反查。
/// @thread_safety 同步只读输入，工作区和发布账目归本次调用独占。
pub fn trace_published_mixed_chain<'a>(
    items: impl ExactSizeIterator<Item = (Operation, Input<'a>)> + Clone,
    cancel: CancellationToken<'_>, input_bytes: u64, outer: u64,
) -> Result<PublishedMixedChainTrace> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = ordered_chain::admit(items.clone(), cancel, input_bytes, control(outer)?, WORKING_SET_LIMIT)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    execute(items, cancel, &ledger, || {})
}

fn control(outer: u64) -> Result<u64> {
    let local = size_of::<(
        [Program<'_, '_>; 6], [Writes<'_>; 5], [RegionChainSide; 8], [Operation; 12],
        [BudgetedScratch<'_, [u32; 4]>; 3], [Result<PublishedMixedChainTrace>; 4],
        [BudgetedScratch<'_, Operation>; 2], [usize; 56], [u32; 32],
    )>() as u64;
    super::control(outer)?.checked_add(local).ok_or_else(capacity_error)
}

fn execute<'a>(
    items: impl ExactSizeIterator<Item = (Operation, Input<'a>)> + Clone, cancel: CancellationToken<'_>,
    ledger: &ResourceLedger, before_commit: impl FnOnce(),
) -> Result<PublishedMixedChainTrace> {
    let pending = ordered_chain::with_chain(items, cancel, ledger, true, |g, f, a, cover, extra| {
        let (directory, ops, writes) = extra.ok_or_else(rejected)?;
        let program = Program { ops: ops.as_slice(), writes: &writes };
        prepare_trace(g, f, a, cover, directory, Some(program), ledger, cancel)
    });
    common::finish(pending, cancel, ledger, before_commit).map(PublishedMixedChainTrace)
}
