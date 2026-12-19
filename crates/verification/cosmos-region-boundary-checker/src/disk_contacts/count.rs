use super::{Disk, order::Orders};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// @brief 从实际原输入核对排序与紧凑映射，再独立计每次 X 低端应获的闭盒对数。
/// @return 每个正直径来源的应有数。已释放活动端点树。
/// @complexity N 个原输入、M 个正直径来源，O(N+M log(M+1)) 时间、O(M) 暂存。
/// 同值按 Y 低端先于高端排序，因此小于查询低端的高端严格低于查询区间。
pub(crate) fn expected<'l>(input: &[Disk], orders: &Orders<'_>, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>) -> Result<BudgetedScratch<'l, u64>> {
    check_orders(input, orders, cancel)?;
    let (x, _) = orders.ends();
    let ranks = orders.y_ranks();
    counts(x, ranks, ledger, cancel)
}

/// 由已核定的两轴端点排列和一基 Y 秩计算每次插入应有的交数。
/// 同时供闭盘和静态场景的独立检查。调用者保证 x 和 ranks 等长并为偶数。
pub(crate) fn counts<'l>(
    x: &[usize], ranks: &[usize], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, u64>> {
    let mut expected = BudgetedScratch::try_allocate_filled(ledger, x.len() / 2, 0u64, cancel)?;
    let mut nodes = BudgetedScratch::try_allocate(ledger, ranks.len())?;
    for _ in ranks {
        observe(cancel)?;
        nodes.push([0u64; 2])?;
    }
    for &event in x {
        observe(cancel)?;
        let id = event / 2;
        let [low, high] = [ranks[2 * id], ranks[2 * id + 1]];
        let insert = event % 2 == 0;
        if insert {
            let before_high = prefix(nodes.as_slice(), high, 0);
            let below_low = prefix(nodes.as_slice(), low - 1, 1);
            expected.as_mut_slice()[id] = before_high.checked_sub(below_low).ok_or_else(rejected)?;
        }
        update(nodes.as_mut_slice(), low, 0, insert)?;
        update(nodes.as_mut_slice(), high, 1, insert)?;
    }
    Ok(expected)
}

fn check_orders(input: &[Disk], orders: &Orders<'_>, cancel: CancellationToken<'_>) -> Result<()> {
    let mut source = orders.source().iter().copied();
    for (id, disk) in input.iter().enumerate() {
        observe(cancel)?;
        if disk.diameter_nm != 0 { require(source.next() == Some(id))?; }
    }
    require(source.next().is_none())?;
    let (x, y) = orders.ends();
    let ranks = orders.y_ranks();
    for (axis, ends) in [x, y].into_iter().enumerate() {
        require(ends.len() / 2 == orders.source().len() && ends.len() % 2 == 0)?;
        let mut last = None;
        for (rank, &event) in ends.iter().enumerate() {
            observe(cancel)?;
            let &id = orders.source().get(event / 2).ok_or_else(rejected)?;
            let disk = input[id];
            let center = if axis == 0 { disk.center.x() } else { disk.center.y() };
            let low = event % 2 == 0;
            let d = i64::from(disk.diameter_nm);
            let edge = i64::from(center) * 2 + if low { -d } else { d };
            let next = (edge, !low, id);
            // 长度等于端点全集，且各合法原端点键唯一，严格次序同时证明排列没有遗漏。
            require(last.is_none_or(|old| old < next))?;
            if axis == 1 { require(ranks.get(event) == Some(&(rank + 1)))?; }
            last = Some(next);
        }
    }
    Ok(())
}

/// Fenwick 槽 `rank-1` 分别存两类活动端点的局部计数。排名已独立确认为 1..=N。
/// 只加减同一来源的真实端点，每个前缀至多计入 M 个正直径来源。
fn prefix(nodes: &[[u64; 2]], mut rank: usize, side: usize) -> u64 {
    let mut total = 0;
    while rank != 0 {
        total += nodes[rank - 1][side];
        rank &= rank - 1;
    }
    total
}

fn update(nodes: &mut [[u64; 2]], mut rank: usize, side: usize, insert: bool) -> Result<()> {
    while rank <= nodes.len() {
        let total = &mut nodes[rank - 1][side];
        *total = if insert { *total + 1 } else { total.checked_sub(1).ok_or_else(rejected)? };
        // 端点总数和两倍排序槽在建立 Orders 时均已受检。
        rank += rank & rank.wrapping_neg();
    }
    Ok(())
}
