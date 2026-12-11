use super::{order::Orders, query::Query};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// @brief 独立确认证据的真实来源及闭端顺序，再求每个 X 低端应有的异组闭盒数。
/// @complexity N 为正直径输入数，时间 O(原输入数+N log(N+1))，暂存 O(N)。
pub(super) fn expected<'l>(query: Query<'_>, order: &Orders<'_>, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>) -> Result<BudgetedScratch<'l, u64>> {
    verify_orders(query, order, cancel)?;
    let sources = order.sources.as_slice();
    let ranks = order.y_ranks.as_slice();
    let (x, _) = order.ends();
    let mut result = BudgetedScratch::try_allocate_filled(ledger, sources.len(), 0u64, cancel)?;
    let mut nodes = BudgetedScratch::try_allocate(ledger, ranks.len())?;
    for _ in ranks {
        observe(cancel)?;
        nodes.push([0u32; 4])?;
    }
    for &event in x {
        observe(cancel)?;
        let id = event / 2;
        let own = 2 * usize::from(id >= order.split);
        let other = 2 - own;
        let [low, high] = [ranks[2 * id], ranks[2 * id + 1]];
        let insert = event % 2 == 0;
        if insert {
            // 低端不高于查询上限的活动区间，扣掉高端严格低于查询下限的活动区间。
            let before_high = prefix(nodes.as_slice(), high, other);
            let below_low = prefix(nodes.as_slice(), low - 1, other + 1);
            result.as_mut_slice()[id] = u64::from(before_high.checked_sub(below_low).ok_or_else(rejected)?);
        }
        update(nodes.as_mut_slice(), low, own, insert)?;
        update(nodes.as_mut_slice(), high, own + 1, insert)?;
    }
    Ok(result)
}

fn verify_orders(query: Query<'_>, order: &Orders<'_>, cancel: CancellationToken<'_>) -> Result<()> {
    let sources = order.sources.as_slice();
    let (left, right) = sources.split_at_checked(order.split).ok_or_else(rejected)?;
    for (batch, group) in query.input.into_iter().zip([left, right]) {
        let mut dense = group.iter();
        for (index, segment) in batch.iter().enumerate() {
            observe(cancel)?;
            if segment.diameter_nm != 0 {
                require(dense.next().is_some_and(|s| s.index == index))?;
            }
        }
        require(dense.next().is_none())?;
    }
    let (x, y) = order.ends();
    let ranks = order.y_ranks.as_slice();
    for (axis, ends) in [x, y].into_iter().enumerate() {
        require(ends.len() % 2 == 0 && ends.len() / 2 == sources.len())?;
        let mut previous = None;
        for (rank, &end) in ends.iter().enumerate() {
            observe(cancel)?;
            let source = sources.get(end / 2).ok_or_else(rejected)?;
            let group = usize::from(end / 2 >= order.split);
            let segment = query.input[group][source.index];
            let [a, b] = segment.center.map(|p| i64::from(if axis == 0 { p.x() } else { p.y() }));
            let pad = i64::from(query.threshold) + i64::from(segment.diameter_nm);
            let high = end % 2 != 0;
            let edge = if high { 2 * a.max(b) + pad } else { 2 * a.min(b) - pad };
            let key = (edge, high, group, source.index);
            // 合法键严格递增且数目恰为 2N，因而覆盖所有来源端点。
            require(edge == source.bounds[axis * 2 + end % 2] && previous.is_none_or(|old| old < key))?;
            if axis == 1 { require(ranks.get(end) == Some(&(rank + 1)))?; }
            previous = Some(key);
        }
    }
    Ok(())
}

// 各 Fenwick 通道由一侧实际活动端点组成，任一前缀最多为已受检的单侧 u32 输入数。
fn prefix(nodes: &[[u32; 4]], mut rank: usize, channel: usize) -> u32 {
    let mut total = 0;
    while rank != 0 {
        total += nodes[rank - 1][channel];
        rank &= rank - 1;
    }
    total
}

fn update(nodes: &mut [[u32; 4]], mut rank: usize, channel: usize, insert: bool) -> Result<()> {
    while rank <= nodes.len() {
        let slot = &mut nodes[rank - 1][channel];
        *slot = if insert { *slot + 1 } else { slot.checked_sub(1).ok_or_else(rejected)? };
        // 端点总数不超过双倍排序槽数的一半，循环步的倍增在 usize 范围内。
        rank += rank & rank.wrapping_neg();
    }
    Ok(())
}
