//! 按原目标号更新父组的最小裕量。只有同位变动全部落实后才观察合取。

use super::ClearanceCondition as Condition;
use super::feasible::{capacity_error, freeze_runs, observe, rejected, require};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::Frozen;
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};

#[derive(Default)]
struct Counts { less: u32, equal: u32 }

impl Counts {
    fn slot(&mut self, value: Ordering) -> Option<&mut u32> {
        match value { Less => Some(&mut self.less), Equal => Some(&mut self.equal), Greater => None }
    }

    fn allowed(&self, condition: Condition) -> bool {
        let sign = if self.less > 0 { Less } else if self.equal > 0 { Equal } else { Greater };
        match condition {
            Condition::StrictlyLess => sign == Less,
            Condition::AtMost => sign != Greater,
            Condition::Equal => sign == Equal,
            Condition::NotEqual => sign != Equal,
            Condition::AtLeast => sign != Less,
            Condition::StrictlyGreater => sign == Greater,
        }
    }
}

struct Scan<'a> {
    membership: &'a [u32],
    conditions: &'a [Condition],
    states: &'a mut [Ordering],
    counts: &'a mut [Counts],
    violations: u32,
}

impl Scan<'_> {
    fn replace(&mut self, id: u32, next: Ordering) -> Result<()> {
        let index = id as usize;
        let group = *self.membership.get(index).ok_or_else(rejected)? as usize;
        let rule = *self.conditions.get(group).ok_or_else(rejected)?;
        let counts = self.counts.get_mut(group).ok_or_else(rejected)?;
        let prior = self.states.get_mut(index).ok_or_else(rejected)?;
        let old = counts.allowed(rule);
        if let Some(n) = counts.slot(*prior) { *n = n.checked_sub(1).ok_or_else(rejected)?; }
        if let Some(n) = counts.slot(next) { *n = n.checked_add(1).ok_or_else(capacity_error)?; }
        *prior = next;
        match (old, counts.allowed(rule)) {
            (false, true) => self.violations = self.violations.checked_sub(1).ok_or_else(rejected)?,
            (true, false) => self.violations = self.violations.checked_add(1).ok_or_else(capacity_error)?,
            _ => {}
        }
        Ok(())
    }
}

/// @brief 对每组取最小裕量符号，再在同一行程单元合取所有组条件。
/// @pre 原图已签发，首末全列。每个原目标恰有一个有效组号，各组非空。
/// changes 为可重复遍历同一不可变切片的迭代器，复制迭代器不复制载荷。
/// @post 点和右侧分别在全组更新后记入，保留孤立点。仅交付待核验的冻结候选。
/// @complexity N 项、P 组、H 个位置、K 次变动。O(N+P+H+K) 时间，O(N+P+H) 独占空间。
pub fn build_grouped<'l, I: Clone + Iterator<Item = (u32, Ordering, Option<Ordering>)>>(
    events: impl Iterator<Item = (bool, I)>, membership: &[u32], conditions: &[Condition],
    cells: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    observe(cancel)?;
    let mut flags = BudgetedScratch::try_allocate(ledger, cells)?;
    let mut runs = 0u64;
    {
        let mut states = BudgetedScratch::try_allocate(ledger, membership.len())?;
        let mut counts = BudgetedScratch::try_allocate(ledger, conditions.len())?;
        // 首组全列，初始 Greater 仅作为未填入的占位，首次观察前必被全部覆盖。
        for _ in membership { observe(cancel)?; states.push(Greater)?; }
        let mut initial = 0u32;
        for &rule in conditions {
            observe(cancel)?;
            let empty = Counts::default();
            if !empty.allowed(rule) { initial = initial.checked_add(1).ok_or_else(capacity_error)?; }
            counts.push(empty)?;
        }
        let mut scan = Scan {
            membership, conditions, states: states.as_mut_slice(),
            counts: counts.as_mut_slice(), violations: initial,
        };
        for (has_after, changes) in events {
            observe(cancel)?;
            for right in [false, true] {
                if right && !has_after { break; }
                for (id, at, after) in changes.clone() {
                    observe(cancel)?;
                    let value = if right { after.ok_or_else(rejected)? } else { at };
                    scan.replace(id, value)?;
                }
                let ok = scan.violations == 0;
                if ok && flags.as_slice().last() != Some(&1) {
                    runs = runs.checked_add(1).ok_or_else(capacity_error)?;
                }
                flags.push(u8::from(ok))?;
            }
        }
    }
    require(flags.as_slice().len() == cells)?;
    freeze_runs(flags, runs, ledger, cancel)
}

/// 分组扫描的额外控制与返回槽。冻结载荷的构造控制由调用方统一计量。
pub fn grouped_controls() -> u64 {
    core::mem::size_of::<(
        [Result<BudgetedScratch<'_, Counts>>; 4], [Result<BudgetedScratch<'_, Ordering>>; 4],
        [Scan<'_>; 4], [Counts; 16], [Condition; 16], [usize; 64],
    )>() as u64
}
