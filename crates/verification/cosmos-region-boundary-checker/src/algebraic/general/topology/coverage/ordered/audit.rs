//! 核验路径。用最后一次强制写入及其后异或的奇偶直接解释指令语义。
use super::{Operation, filled};
use crate::error::{capacity_error, observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

#[derive(Clone, Copy, Default)]
struct Bin {
    writes: usize,
    parity: bool,
}

pub(super) struct Tally<'a, 'l> {
    ops: &'a [Operation],
    slots: BudgetedScratch<'l, Bin>,
    active: BudgetedScratch<'l, bool>,
    depth: i64,
    total: Bin,
}

fn adjust(bin: &mut Bin, op: Operation, inside: bool) -> Result<()> {
    let write = match op {
        Operation::Intersection => !inside,
        Operation::Union | Operation::Difference => inside,
        Operation::SymmetricDifference => {
            bin.parity = !bin.parity;
            return Ok(());
        }
    };
    bin.writes = if write { bin.writes.checked_add(1) } else { bin.writes.checked_sub(1) }
        .ok_or_else(rejected)?;
    Ok(())
}

impl<'a, 'l> Tally<'a, 'l> {
    /// @brief 所有位置在外部时，只有与空值求交强制写假。
    /// @post 一基树状数组各格存放所辖区间的强制写入数和有效异或的奇偶。
    pub(super) fn new(ops: &'a [Operation], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<Self> {
        let n = ops.len();
        require(n > 0)?;
        let mut slots = filled(ledger, n.checked_add(1).ok_or_else(capacity_error)?, Bin::default(), cancel)?;
        let mut total = Bin::default();
        let bins = slots.as_mut_slice();
        for i in 1..=n {
            observe(cancel)?;
            if ops[i - 1] == Operation::Intersection {
                total.writes += 1;
                bins[i].writes += 1;
            }
            let parent = i.checked_add(i & i.wrapping_neg()).ok_or_else(capacity_error)?;
            if parent <= n { bins[parent].writes += bins[i].writes; }
        }
        Ok(Self { ops, slots, active: filled(ledger, n, false, cancel)?, depth: 0, total })
    }

    /// 更新自身与二进索引上覆盖该位置的所有格。无递归与外部暂存。
    pub(super) fn flip(&mut self, pos: usize) -> Result<()> {
        let active = &mut self.active.as_mut_slice()[pos];
        *active = !*active;
        let op = self.ops[pos];
        self.depth = self.depth.checked_add(if *active { 1 } else { -1 }).ok_or_else(capacity_error)?;
        adjust(&mut self.total, op, *active)?;
        let mut i = pos + 1;
        while i <= self.ops.len() {
            adjust(&mut self.slots.as_mut_slice()[i], op, *active)?;
            i = i.checked_add(i & i.wrapping_neg()).ok_or_else(capacity_error)?;
        }
        Ok(())
    }

    /// @brief 找到强制数还小于总数的最长前缀。紧接的一项就是最后一次强制。
    /// @post 该项不会同时异或，故总奇偶去掉前缀即为后缀。无强制则从假开始。
    /// @complexity O(log(N+1)) 次格访问，前缀长度不超过实际指令数。
    pub(super) fn decision(&self) -> Result<([i64; 2], usize)> {
        let mut last = super::NONE;
        let mut bit = self.total.parity;
        if self.total.writes != 0 {
            let mut remain = self.total.writes;
            let mut taken = 0usize;
            let mut step = self.ops.len().checked_next_power_of_two().ok_or_else(capacity_error)?;
            while step > 0 {
                let next = taken.checked_add(step).ok_or_else(capacity_error)?;
                if let Some(bin) = self.slots.as_slice().get(next) {
                    if bin.writes < remain {
                        remain -= bin.writes;
                        bit ^= bin.parity;
                        taken = next;
                    }
                }
                step /= 2;
            }
            require(remain == 1)?;
            last = taken;
            let op = *self.ops.get(taken).ok_or_else(rejected)?;
            let inside = self.active.as_slice()[taken];
            match op {
                Operation::Union if inside => bit = !bit,
                Operation::Difference if inside => (),
                Operation::Intersection if !inside => (),
                _ => return Err(rejected()),
            }
        }
        Ok(([self.depth, i64::from(bit)], last))
    }
}
