//! 构造路径。每个子区间按指令原序组合成作用于当前成员位的一元函数。
use super::{Operation, filled};
use crate::error::{capacity_error, observe, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

type Map = [bool; 2];
const IDENTITY: Map = [false, true];

fn operation(op: Operation, inside: bool) -> Map {
    match op {
        Operation::Union => [inside, true],
        Operation::Intersection => [false, inside],
        Operation::Difference => [false, !inside],
        Operation::SymmetricDifference => [inside, !inside],
    }
}

fn update(tree: &mut [Map], node: usize) {
    let [a, b] = tree[2 * node];
    let next = tree[2 * node + 1];
    tree[node] = [next[usize::from(a)], next[usize::from(b)]];
}

pub(super) struct Composition<'a, 'l> {
    ops: &'a [Operation],
    inside: BudgetedScratch<'l, bool>,
    tree: BudgetedScratch<'l, Map>,
    depth: i64,
}

impl<'a, 'l> Composition<'a, 'l> {
    /// @pre 位置零为并入种子。长度已受检，所有位置初值均为外部。
    /// @post 空区域仍参与运算，与空集求交的叶子必须把已有真值清空。
    pub(super) fn new(ops: &'a [Operation], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<Self> {
        require(!ops.is_empty())?;
        let base = ops.len().checked_next_power_of_two().ok_or_else(capacity_error)?;
        let capacity = base.checked_mul(2).ok_or_else(capacity_error)?;
        let mut tree = filled(ledger, capacity, IDENTITY, cancel)?;
        for (i, &op) in ops.iter().enumerate() {
            observe(cancel)?;
            tree.as_mut_slice()[base + i] = operation(op, false);
        }
        for parent in (1..base).rev() {
            observe(cancel)?;
            update(tree.as_mut_slice(), parent);
        }
        Ok(Self { ops, inside: filled(ledger, ops.len(), false, cancel)?, tree, depth: 0 })
    }

    /// 同步翻转一个有界位置，至多走一条由受检容量限定的根路径。
    pub(super) fn flip(&mut self, pos: usize) -> Result<()> {
        let member = &mut self.inside.as_mut_slice()[pos];
        *member = !*member;
        self.depth = self.depth.checked_add(if *member { 1 } else { -1 }).ok_or_else(capacity_error)?;
        let tree = self.tree.as_mut_slice();
        let mut node = tree.len() / 2 + pos;
        tree[node] = operation(self.ops[pos], *member);
        while node > 1 {
            node /= 2;
            update(tree, node);
        }
        Ok(())
    }

    /// 复合为常量恰在至少含有一个常量叶时成立。右子优先，补齐叶为恒等。
    /// 仅追溯入口调用，每周期 O(log(N+1))，无分配。
    pub(super) fn last_write(&self) -> usize {
        let tree = self.tree.as_slice();
        if tree[1][0] != tree[1][1] { return super::NONE; }
        let base = tree.len() / 2;
        let mut at = 1;
        while at < base {
            let right = 2 * at + 1;
            at = if tree[right][0] == tree[right][1] { right } else { right - 1 };
        }
        at - base
    }

    pub(super) fn score(&self) -> [i64; 2] {
        [self.depth, i64::from(self.tree.as_slice()[1][0])]
    }
}
