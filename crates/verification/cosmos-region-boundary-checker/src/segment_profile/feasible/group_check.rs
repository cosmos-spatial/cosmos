//! 从单目标相邻变动恢复覆盖的结束号。按每组两类覆盖的最远右界独立判断真值。

use super::{ClearanceCondition as Condition, check::{cover, verify_runs}};
use super::super::{ClearanceMap, map::Path};
use crate::error::{cancel_at, capacity_error, observe_at, rejected, require};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

const STAGE: ErrorStage = ErrorStage::CandidateValidation;

#[derive(Default)]
pub(super) struct Reach {
    cursor: usize,
    less: usize,
    equal: usize,
}

impl Reach {
    // 在 [cursor, limit) 内，所有旧贡献均已开始，新贡献尚未开始。
    // Less 占优。即便等号暂时被遮蔽，原来较远的等号右界仍须保留。
    fn advance(&mut self, limit: usize, rule: Condition, delta: &mut [i64]) -> Result<()> {
        require(self.cursor <= limit && limit < delta.len())?;
        let a = self.cursor.max(self.less.min(limit));
        let b = a.max(self.equal.min(limit));
        let (deny_less, deny_equal, deny_greater) = match rule {
            Condition::StrictlyLess => (false, true, true),
            Condition::AtMost => (false, false, true),
            Condition::Equal => (true, false, true),
            Condition::NotEqual => (false, true, false),
            Condition::AtLeast => (true, false, false),
            Condition::StrictlyGreater => (true, true, false),
        };
        if deny_less && self.cursor < a { cover(delta, self.cursor, a)?; }
        if deny_equal && a < b { cover(delta, a, b)?; }
        if deny_greater && b < limit { cover(delta, b, limit)?; }
        self.cursor = limit;
        Ok(())
    }

    fn include(&mut self, sign: Ordering, end: usize) {
        match sign {
            Less => self.less = self.less.max(end),
            Equal => self.equal = self.equal.max(end),
            Greater => {}
        }
    }
}

/// @brief 逆序核对每行的下一变动，将其右侧开区间扩至下次变动点之前。
/// @post ends 依原事件与组内原行次序排列，尾组没有右区间。下标只在本图内解释。
fn right_ends<'l, S: Path>(
    map: &ClearanceMap<S>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, u64>> {
    let mut count = 0usize;
    for event in map.iter() {
        observe_at(cancel, STAGE)?;
        count = count.checked_add(event.changes().len()).ok_or_else(capacity_error)?;
    }
    let mut ends = BudgetedScratch::try_allocate_filled(ledger, count, 0u64, cancel)
        .map_err(cancel_at(STAGE))?;
    let mut next = BudgetedScratch::try_allocate_filled(ledger, map.target_count() as usize, u64::MAX, cancel)
        .map_err(cancel_at(STAGE))?;
    for i in (0..map.len()).rev() {
        observe_at(cancel, STAGE)?;
        let event = map.get(i).ok_or_else(rejected)?;
        let len = event.changes().len();
        let start = count.checked_sub(len).ok_or_else(rejected)?;
        for (row, slot) in event.changes().zip(&mut ends.as_mut_slice()[start..count]) {
            observe_at(cancel, STAGE)?;
            let j = next.as_mut_slice().get_mut(row.index as usize).ok_or_else(rejected)?;
            if row.after.is_some() {
                require(*j > i as u64 && *j < map.len() as u64)?;
                *slot = j.checked_mul(2).ok_or_else(capacity_error)?;
            } else {
                require(i + 1 == map.len() && *j == u64::MAX)?;
            }
            *j = i as u64;
        }
        count = start;
    }
    require(count == 0)?;
    Ok(ends)
}

/// @brief 按开始单元单调扫描每组覆盖，独立生成违规差分，再核对最大连续分量。
/// @pre 原图已签发，归属和条件已验证。右侧贡献要在同位的全部点贡献之后进入。
/// @post 与前向计数独立。检查错误或取消时不保留任何临时表。
/// @complexity N 个目标、P 组、H 个位置、K 次出现。O(N+P+H+K) 时间和受控存储。
pub(super) fn frozen<S: Path>(
    map: &ClearanceMap<S>, membership: &[u32], conditions: &[Condition], words: &[u64],
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    observe_at(cancel, STAGE)?;
    let ends = right_ends(map, ledger, cancel)?;
    let slots = map.len().checked_mul(2).ok_or_else(capacity_error)?;
    let cells = slots.checked_sub(1).ok_or_else(rejected)?;
    let mut reach = BudgetedScratch::try_allocate(ledger, conditions.len())?;
    for _ in conditions {
        observe_at(cancel, STAGE)?;
        reach.push(Reach::default())?;
    }
    let mut diff = BudgetedScratch::try_allocate(ledger, slots)?;
    for _ in 0..slots {
        observe_at(cancel, STAGE)?;
        diff.push(0i64)?;
    }
    let mut offset = 0usize;
    for (i, event) in map.iter().enumerate() {
        observe_at(cancel, STAGE)?;
        let stop = offset.checked_add(event.changes().len()).ok_or_else(capacity_error)?;
        let row_ends = ends.as_slice().get(offset..stop).ok_or_else(rejected)?;
        for right in [false, true] {
            if right && i + 1 == map.len() { break; }
            let start = 2 * i + usize::from(right);
            for (row, &last) in event.changes().zip(row_ends) {
                observe_at(cancel, STAGE)?;
                let group = *membership.get(row.index as usize).ok_or_else(rejected)? as usize;
                let rule = *conditions.get(group).ok_or_else(rejected)?;
                let r = reach.as_mut_slice().get_mut(group).ok_or_else(rejected)?;
                let (sign, end) = if right {
                    (row.after.ok_or_else(rejected)?, usize::try_from(last).map_err(|_| capacity_error())?)
                } else {
                    (row.at, start + 1)
                };
                require(start < end && end <= cells)?;
                r.advance(start, rule, diff.as_mut_slice())?;
                r.include(sign, end);
            }
        }
        offset = stop;
    }
    require(offset == ends.as_slice().len())?;
    for (r, &rule) in reach.as_mut_slice().iter_mut().zip(conditions) {
        observe_at(cancel, STAGE)?;
        r.advance(cells, rule, diff.as_mut_slice())?;
    }
    verify_runs(diff.as_slice(), conditions.len(), words, cancel)
}
