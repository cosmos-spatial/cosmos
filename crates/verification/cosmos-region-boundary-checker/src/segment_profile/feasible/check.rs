//! 由各目标的下一次变动逆向建立违规覆盖，核对冻结区间表示的每个单元。

use super::{ClearanceRule, super::{ClearanceMap, map::Path}};
use crate::error::{cancel_at, capacity_error, observe_at, rejected, require};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

fn forbidden(value: Ordering, rule: ClearanceRule) -> bool {
    match value {
        Less => true,
        Greater => false,
        Equal => rule == ClearanceRule::StrictlyGreater,
    }
}

pub(super) fn cover(delta: &mut [i64], start: usize, end: usize) -> Result<()> {
    require(start < end && end < delta.len())?;
    // 一个目标每个变动至多贡献点、右侧两段。逐目标写入 ≤4K，分组后 ≤6(2K+P)。K≤53N 且 P≤N≤u32::MAX。
    delta[start] += 1;
    delta[end] -= 1;
    Ok(())
}

/// @brief 独立验证冻结分量的最大性、无遗漏与无误收。任何不一致都拒绝。
/// @pre 已发布图中首尾组列全，各组按原目标号唯一，规则长度已核验。
/// @complexity 每个来源出现至多两次区间加。O(N+H+K) 时间，O(N+H) 独占暂存。
pub(super) fn frozen<S: Path>(
    map: &ClearanceMap<S>, rules: &[ClearanceRule], words: &[u64],
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    let stage = ErrorStage::CandidateValidation;
    observe_at(cancel, stage)?;
    let slots = map.len().checked_mul(2).ok_or_else(capacity_error)?;
    let mut diff = BudgetedScratch::try_allocate(ledger, slots)?;
    for _ in 0..slots {
        observe_at(cancel, stage)?;
        diff.push(0i64)?;
    }
    let mut next = BudgetedScratch::try_allocate_filled(ledger, rules.len(), u64::MAX, cancel)
        .map_err(cancel_at(stage))?;
    for i in (0..map.len()).rev() {
        observe_at(cancel, stage)?;
        let event = map.get(i).ok_or_else(rejected)?;
        for change in event.changes() {
            observe_at(cancel, stage)?;
            let id = change.index as usize;
            let rule = *rules.get(id).ok_or_else(rejected)?;
            let last = next.as_mut_slice().get_mut(id).ok_or_else(rejected)?;
            if forbidden(change.at, rule) { cover(diff.as_mut_slice(), 2 * i, 2 * i + 1)?; }
            if let Some(after) = change.after {
                require(*last < map.len() as u64 && *last > i as u64)?;
                // 直至该来源再次变动，其他来源的中间事件点也在此覆盖之内。
                if forbidden(after, rule) {
                    cover(diff.as_mut_slice(), 2 * i + 1, 2 * (*last as usize))?;
                }
            } else {
                require(i + 1 == map.len() && *last == u64::MAX)?;
            }
            *last = i as u64;
        }
    }
    verify_runs(diff.as_slice(), rules.len(), words, cancel)
}

/// 用独立生成的违规差分核对实际冻结载荷。仅零覆盖允许，每段均须极大。
pub(super) fn verify_runs(
    delta: &[i64], bound: usize, words: &[u64], cancel: CancellationToken<'_>,
) -> Result<()> {
    let stage = ErrorStage::CandidateValidation;
    let cells = delta.len().checked_sub(1).ok_or_else(rejected)?;
    require(words.len() % 2 == 0)?;
    let mut previous = None;
    for pair in words.chunks_exact(2) {
        observe_at(cancel, stage)?;
        require(pair[0] <= pair[1] && pair[1] < cells as u64)?;
        if let Some(last) = previous { require(pair[0] > last + 1)?; }
        previous = Some(pair[1]);
    }
    let mut cursor = 0;
    let mut violations = 0i64;
    for (i, &change) in delta[..cells].iter().enumerate() {
        observe_at(cancel, stage)?;
        violations += change;
        require((0..=bound as i64).contains(&violations))?;
        let mut admitted = false;
        if cursor < words.len() {
            admitted = i as u64 >= words[cursor];
            if i as u64 == words[cursor + 1] { cursor += 2; }
        }
        require(admitted == (violations == 0))?;
    }
    require(cursor == words.len() && violations + delta[cells] == 0)
}
