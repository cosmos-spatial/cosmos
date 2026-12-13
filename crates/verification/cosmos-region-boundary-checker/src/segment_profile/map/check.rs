//! 对同一冻结载荷独立核算来源状态和各类进出量，不调用写入侧计数更新。

use super::{path::Batch, codec, collect::Ordered, result::ClearanceCounts};
use crate::error::{cancel_at, observe_at, rejected, require};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

type Balance = [i64; 3];
const ABSENT: u8 = 3;

fn state(s: Ordering) -> u8 {
    match s { Less => 0, Equal => 1, Greater => 2 }
}

fn amounts(counts: ClearanceCounts) -> Balance {
    [counts.less(), counts.equal(), counts.greater()].map(i64::from)
}

fn balance(before: Balance, departing: Balance, entering: Balance) -> Result<Balance> {
    let mut result = [0; 3];
    for i in 0..3 {
        require(departing[i] <= before[i])?;
        // 每类的每项都不超过目标总数 u32::MAX，i64 足以容纳三项。
        result[i] = before[i] - departing[i] + entering[i];
    }
    Ok(result)
}

/// @brief 核对实际冻结组的代表参数、各来源及三态计数。
/// @pre order 已核销完整单对切点表，targets 为原切片规模。
/// @post 仅接受已核代表的完整编码。未验证的数值不参加任何根式运算。
/// @complexity O(H+K+N) 时间及 N 字节的受控状态表，验证后归还。
pub(super) fn frozen<S: Batch>(
    table: &Ordered<'_, S>, words: &[u64], targets: u32, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let stage = ErrorStage::CandidateValidation;
    observe_at(cancel, stage)?;
    let groups = table.groups();
    let header = S::WIDTH.checked_add(4).ok_or_else(rejected)?;
    let base = groups.checked_mul(header).ok_or_else(rejected)?;
    require(base.checked_add(table.occurrences()) == Some(words.len()))?;
    let mut active = BudgetedScratch::try_allocate_filled(ledger, targets as usize, ABSENT, cancel)
        .map_err(cancel_at(stage))?;
    let mut previous = [0; 3];
    for i in 0..groups {
        observe_at(cancel, stage)?;
        let (begin, ids, representative) = table.group(i)?;
        let event = codec::event::<S>(words, groups, targets, i).ok_or_else(rejected)?;
        require(S::same(event.parameter, representative))?;
        require(words[i * header + S::WIDTH] == begin as u64)?;
        require(event.changes.len() == ids.len())?;
        if i == 0 || i + 1 == groups { require(ids.len() == targets as usize)?; }
        let mut outgoing = [0i64; 3];
        let mut at = [0i64; 3];
        let mut next = [0i64; 3];
        for (&id, &word) in ids.iter().zip(event.changes) {
            observe_at(cancel, stage)?;
            let row = codec::change(word).ok_or_else(rejected)?;
            let knot = table.knot(id)?;
            require(row.index == id.target && row.at == knot.at && row.after == knot.after)?;
            let slot = active.as_mut_slice().get_mut(row.index as usize).ok_or_else(rejected)?;
            require((*slot == ABSENT) == (i == 0))?;
            if *slot != ABSENT { outgoing[usize::from(*slot)] += 1; }
            at[usize::from(state(row.at))] += 1;
            require(row.after.is_none() == (i + 1 == groups))?;
            *slot = row.after.map_or(ABSENT, state);
            if *slot != ABSENT { next[usize::from(*slot)] += 1; }
        }
        require(amounts(event.at) == balance(previous, outgoing, at)?)?;
        previous = balance(previous, outgoing, next)?;
        require(event.after.map_or([0; 3], amounts) == previous)?;
    }
    require(previous == [0; 3])
}
