//! 以另一组活动低端、高端的前缀差独立核对每个 X 低端应见的闭盒对数。

use crate::closed_boxes::Orders;
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// @brief 验证两轴全排列与 Y 秩，再按每个 X 低端求独立的异组覆盖数。
/// @pre 应先从原输入验证来源绑定、盒边界、组别及每轴低端不高于高端；每侧至多 u32::MAX 个。
/// @post 返回与稠密原号对应的计数，尚须逐对核对覆盖与唯一性。无共享写入。
/// @complexity N 个来源，时间 O(N log(N+1))，受控暂存 O(N)。
pub(crate) fn expected<'l>(order: &Orders<'_>, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>) -> Result<BudgetedScratch<'l, u64>> {
    let sources = order.sources.as_slice();
    let ranks = order.y_ranks.as_slice();
    let (x, y) = order.ends();
    for (axis, ends) in [x, y].into_iter().enumerate() {
        require(ends.len() % 2 == 0 && ends.len() / 2 == sources.len())?;
        let mut previous = None;
        for (rank, &end) in ends.iter().enumerate() {
            observe(cancel)?;
            let id = end / 2;
            let source = sources.get(id).ok_or_else(rejected)?;
            let high = end % 2 != 0;
            let edge = source.bounds[axis * 2 + end % 2];
            let key = (edge, high, id);
            // 同值按稠密号，来源按侧及原号递增。严格递增的 2N 个键恰覆盖全域。
            require(previous.is_none_or(|old| old < key))?;
            if axis == 1 { require(ranks.get(end) == Some(&(rank + 1)))?; }
            previous = Some(key);
        }
    }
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
