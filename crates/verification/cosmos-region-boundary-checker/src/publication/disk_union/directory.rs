use super::{draft::Draft, geometry::center, number::Numbers};
use crate::{Disk, error::{observe, rejected, require}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::try_sort;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

/// 两点和两边以原组号相邻存放。每条边从同槽编号的点出发，到同组另一点结束。
/// 置换只改变公开编号。每个内部的唯一游走从较小稳定边号出发。
pub(super) struct Directory<'l> {
    pub(super) points: Numbering<'l>,
    pub(super) edges: Numbering<'l>,
    pub(super) walks: Numbering<'l>,
}

impl<'l> Directory<'l> {
    /// @brief 按精确坐标和载体生成稳定编号，所有比较均保持真实数值顺序。
    /// @complexity G 个组，O(G log(G+1)) 次比较，O(G) 双向置换槽。
    pub(super) fn new(
        draft: &Draft<'_, '_>, path_count: usize, items: usize, numbers: &mut Numbers<'_, '_>,
        ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let points = Numbering::sorted(items, ledger, cancel, |a, b| {
            let [a, b] = [draft.point(a)?, draft.point(b)?];
            numbers.order(a.terms()?, b.terms()?)
        })?;
        let edges = Numbering::sorted(items, ledger, cancel, |a, b| {
            let [left, right] = [draft.carrier(a)?, draft.carrier(b)?];
            Ok(edge_key(left, points.number(a)?).cmp(&edge_key(right, points.number(b)?)))
        })?;
        let mut order = BudgetedScratch::try_allocate(ledger, path_count)?;
        for (stable, &edge) in edges.sources().iter().enumerate() {
            observe(cancel)?;
            if stable < edges.number(edge ^ 1)? {
                order.push(edge / 2)?;
            }
        }
        let walks = Numbering::from_order(order, path_count, ledger, cancel)?;
        Ok(Self { points, edges, walks })
    }
}

pub(super) fn edge_key(disk: Disk, start: usize) -> ([i64; 2], u32, usize) {
    // 正直径平方严格递增。起点与载体已经互异的边无需再比较终点和固定的 CCW。
    (center(disk), disk.diameter_nm, start)
}

pub(super) struct Numbering<'l> {
    order: BudgetedScratch<'l, usize>,
    inverse: BudgetedScratch<'l, usize>,
}

impl<'l> Numbering<'l> {
    fn sorted(
        count: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>, mut compare: impl FnMut(usize, usize) -> Result<Ordering>,
    ) -> Result<Self> {
        let mut order = BudgetedScratch::try_allocate(ledger, count)?;
        for id in 0..count {
            observe(cancel)?;
            order.push(id)?;
        }
        try_sort(order.as_mut_slice(), |&a, &b| { observe(cancel)?; compare(a, b) })?;
        Self::from_order(order, count, ledger, cancel)
    }

    fn from_order(
        order: BudgetedScratch<'l, usize>, count: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        require(order.as_slice().len() == count)?;
        let mut inverse = BudgetedScratch::try_allocate(ledger, count)?;
        for _ in 0..count {
            observe(cancel)?;
            inverse.push(usize::MAX)?;
        }
        for (stable, &local) in order.as_slice().iter().enumerate() {
            observe(cancel)?;
            let slot = inverse.as_mut_slice().get_mut(local).ok_or_else(rejected)?;
            require(*slot == usize::MAX)?;
            *slot = stable;
        }
        Ok(Self { order, inverse })
    }

    pub(super) fn sources(&self) -> &[usize] { self.order.as_slice() }
    pub(super) fn number(&self, source: usize) -> Result<usize> { self.inverse.as_slice().get(source).copied().ok_or_else(rejected) }
}
