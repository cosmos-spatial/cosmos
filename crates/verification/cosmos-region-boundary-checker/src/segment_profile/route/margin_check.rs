//! 以严格数、非严格数独立检查各组，先证实出现排列，再按片和同位边界消费。
//! 在任一切点有两个独立问题，分别是点本身及其右侧开区间是否满足条件。

use super::{RoutePosition, check, collect::Original, margin_events::{Event, Piece, Table}};
use crate::error::{cancel_at, capacity_error, observe_at, rejected, require};
use crate::segment_profile::blocks::Rows;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_runtime::ResourceLedger;

fn sign([strict, weak]: [i64; 2], targets: i64) -> Result<Ordering> {
    require(0 <= strict && strict <= weak && weak <= targets)?;
    Ok(match (strict, weak) { (0, 0) => Greater, (0, _) => Equal, _ => Less })
}

// 同一目标在组内只出现一次。每个通道的增量绝对值最多为目标数，i64 足够。
fn difference(left: Ordering, new: Ordering) -> [i64; 2] {
    [i64::from(new == Less) - i64::from(left == Less),
     i64::from(new <= Equal) - i64::from(left <= Equal)]
}

fn row(
    rows: &mut Rows<'_, Original>, position: RoutePosition, at: Ordering, after: Option<Ordering>,
    expected: (Ordering, Option<Ordering>),
) -> Result<()> {
    let index = rows.len();
    rows.append(Original { position, at, after })?;
    let saved = rows.get(index)?;
    check::same(saved.position, position)?;
    require((saved.at, saved.after) == expected)
}

/// 同一原片的每个目标只有一条严格递增的局部序列，故三项键无重复。
/// 检查长度、域和严格序即核销全部内部出现，不需要按原目标数为每片建表。
fn permutation(
    table: &mut Table<'_>, ids: &[usize], targets: u32, cancel: CancellationToken<'_>,
) -> Result<()> {
    require(ids.len() == table.events.len())?;
    let mut previous: Option<Event> = None;
    for &id in ids {
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        require(id < table.events.len())?;
        let e = table.events.get(id)?;
        require((e.pos.piece as usize) < table.pieces.as_slice().len() && e.target < targets)?;
        if let Some(prev) = previous {
            match table.compare(prev, e, cancel)? {
                Less => (),
                Equal => require(prev.target < e.target)?,
                Greater => return Err(rejected()),
            }
        }
        previous = Some(e);
    }
    Ok(())
}

/// 从本组最小目标号出发，读到下一个不同实值或本片结束。
fn group(
    table: &mut Table<'_>, ids: &[usize], left: [i64; 2], cancel: CancellationToken<'_>,
) -> Result<(usize, [i64; 2], [i64; 2])> {
    let first = table.events.get(*ids.first().ok_or_else(rejected)?)?;
    let (mut at, mut right) = (left, left);
    let mut n = 0;
    for &id in ids {
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        let e = table.events.get(id)?;
        if n > 0 && table.compare(first, e, cancel)? != Equal { break; }
        let a = difference(e.left, e.at);
        let b = difference(e.left, e.right);
        for k in [0, 1] {
            at[k] += a[k];
            right[k] += b[k];
        }
        n += 1;
    }
    require(n > 0)?;
    Ok((n, at, right))
}

/// @brief 核销排序，独立推导每个同位组的比较，再保留两端以供统一的接头回读。
/// @pre 每个原片至少一个参数开区间，目标组非空。table 独占同一账目的数值区。
/// @post 每个内部组交付一行，原式来自最小目标原号。组末与原片末开区间计数必须一致。
/// @complexity N 个原片、J 个出现，O(N+J) 时间及受控暂存。失败时放弃整份候选。
pub(super) fn reduce<'l>(
    table: &mut Table<'_>, ids: &[usize], targets: u32, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Rows<'l, Original>> {
    let validate = cancel_at(ErrorStage::CandidateValidation);
    permutation(table, ids, targets, cancel).map_err(validate)?;
    let count = table.pieces.as_slice().len();
    let limit = count.checked_mul(2).and_then(|n| n.checked_add(ids.len())).ok_or_else(capacity_error)?;
    let mut rows = Rows::new(ledger, limit);
    let targets = i64::from(targets);
    let mut next = 0;
    for i in 0..count {
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        let piece = u32::try_from(i).map_err(|_| capacity_error())?;
        let Piece { ends, candidate, start, end, first, last } = table.pieces.as_slice()[i];
        let (lo, mut active, hi) = candidate.split();
        let mut left = first;
        row(&mut rows, RoutePosition { piece, parameter: ends[0] },
            lo, Some(active.relation()), (start, Some(sign(first, targets)?)))?;
        while let Some(&id) = ids.get(next) {
            let e = table.events.get(id)?;
            if e.pos.piece != piece { break; }
            let (size, at, right) = group(table, &ids[next..], left, cancel).map_err(validate)?;
            let stop = next.checked_add(size).ok_or_else(capacity_error)?;
            let point = active.advance(&ids[next..stop], |j| {
                let x = table.events.get(j)?;
                Ok([x.left, x.at, x.right])
            }, cancel).map_err(cancel_at(ErrorStage::CandidateConstruction))?;
            row(&mut rows, e.pos, point, Some(active.relation()),
                (sign(at, targets)?, Some(sign(right, targets)?)))?;
            left = right;
            next = stop;
        }
        require(left == last)?;
        row(&mut rows, RoutePosition { piece, parameter: ends[1] }, hi, None, (end, None))?;
    }
    require(next == ids.len())?;
    Ok(rows)
}
