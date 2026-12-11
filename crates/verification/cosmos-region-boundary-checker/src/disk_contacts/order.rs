use super::Disk;
use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{try_sort, visit_ranked_closed_boxes};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

mod radix;
#[cfg(test)]
mod tests;

/// 非空来源的稠密索引及正直径闭盒的两轴端点顺序。
pub(crate) struct Orders<'l> {
    source: BudgetedScratch<'l, usize>,
    ends: BudgetedScratch<'l, usize>,
    y_ranks: BudgetedScratch<'l, usize>,
    tree: BudgetedScratch<'l, usize>,
}

impl<'l> Orders<'l> {
    /// @brief 建立两轴闭端全序和从一开始的 Y 秩。
    /// @pre count 为输入中正直径圆盘数。每个圆心已准入 P0。
    /// @post 同值低端先于高端，同侧按原来源序。所有暂存归同次账目。
    /// @complexity N 为原输入数，E 为正盘端点数。大批建序用固定五轮稳定排序，
    /// O(N+E) 时间和 O(E) 存储，小批沿用原地堆排序 O(N+E log(E+1))。
    pub(crate) fn build(input: &[Disk], count: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<Self> {
        let events = count.checked_mul(2).ok_or_else(capacity_error)?;
        let slots = events.checked_mul(2).ok_or_else(capacity_error)?;
        let nodes = if events == 0 { 0 } else {
            events.checked_next_power_of_two().and_then(|n| n.checked_mul(2)).ok_or_else(capacity_error)?
        };
        let mut source = BudgetedScratch::try_allocate(ledger, count)?;
        for (id, disk) in input.iter().enumerate() {
            observe(cancel)?;
            if disk.diameter_nm != 0 { source.push(id)?; }
        }
        let mut ends = BudgetedScratch::try_allocate(ledger, slots)?;
        for _ in 0..2 {
            for end in 0..events {
                observe(cancel)?;
                ends.push(end)?;
            }
        }
        let (x, y) = ends.as_mut_slice().split_at_mut(events);
        let (y_ranks, tree) = if events >= radix::MIN_ENDPOINTS {
            let mut y_ranks = zeroed(ledger, events, cancel)?;
            let mut tree = zeroed(ledger, nodes, cancel)?;
            // 查询尚未开始，复用树的两个等长区和最终 Y 秩区前缀。
            let (keys, rest) = tree.as_mut_slice().split_at_mut(events);
            let alternate = &mut rest[..events];
            let histogram = &mut y_ranks.as_mut_slice()[..radix::BUCKETS];
            sort_axes([x, &mut *y], |axis, order| {
                radix::sort(input, source.as_slice(), axis, order, keys, alternate, histogram, cancel)
            })?;
            fill_ranks(y, y_ranks.as_mut_slice(), cancel)?;
            (y_ranks, tree)
        } else {
            sort_axes([x, &mut *y], |axis, order| {
                sort_by_comparison(input, source.as_slice(), axis, order, cancel)
            })?;
            let mut y_ranks = zeroed(ledger, events, cancel)?;
            fill_ranks(y, y_ranks.as_mut_slice(), cancel)?;
            (y_ranks, zeroed(ledger, nodes, cancel)?)
        };
        Ok(Self { source, ends, y_ranks, tree })
    }

    pub(crate) fn source(&self) -> &[usize] { self.source.as_slice() }

    pub(super) fn ends(&self) -> (&[usize], &[usize]) {
        self.ends.as_slice().split_at(self.y_ranks.as_slice().len())
    }

    pub(super) fn y_ranks(&self) -> &[usize] { self.y_ranks.as_slice() }

    /// @brief 按较晚 X 低端分组，每组按较早活动盒的 Y 低端发出闭盒对。
    /// @pre 两轴低端先于同坐标的高端，同侧相同坐标按原序号排序。
    /// @complexity O((M+B)log(M+1))，M 为非空来源数，B 为闭盒对数。遍历不再申请。
    pub(crate) fn visit(&mut self, cancel: CancellationToken<'_>, mut emit: impl FnMut([usize; 2], [usize; 2]) -> Result<()>) -> Result<usize> {
        let ranks = self.y_ranks.as_slice();
        let source = self.source.as_slice();
        let (x, y) = self.ends.as_slice().split_at(ranks.len());
        visit_ranked_closed_boxes([y, x], |id| [ranks[id * 2], ranks[id * 2 + 1]],
            self.tree.as_mut_slice(), cancel, |_, [a, b]| emit([a, b], [source[a], source[b]]))
    }
}

fn sort_axes(axes: [&mut [usize]; 2], mut sort: impl FnMut(usize, &mut [usize]) -> Result<()>) -> Result<()> {
    for (axis, order) in axes.into_iter().enumerate() {
        sort(axis, order)?;
    }
    Ok(())
}

fn sort_by_comparison(input: &[Disk], source: &[usize], axis: usize, order: &mut [usize], cancel: CancellationToken<'_>) -> Result<()> {
    try_sort(order, |&a, &b| {
        observe(cancel)?;
        let key = |end| endpoint(input[source[end / 2]], axis, end % 2, end / 2);
        Ok(key(a).cmp(&key(b)))
    })
}

fn fill_ranks(y: &[usize], ranks: &mut [usize], cancel: CancellationToken<'_>) -> Result<()> {
    for (index, &end) in y.iter().enumerate() {
        observe(cancel)?;
        ranks[end] = index + 1;
    }
    Ok(())
}

fn zeroed<'l>(ledger: &'l ResourceLedger, count: usize, cancel: CancellationToken<'_>) -> Result<BudgetedScratch<'l, usize>> {
    let mut scratch = BudgetedScratch::try_allocate(ledger, count)?;
    for _ in 0..count {
        observe(cancel)?;
        scratch.push(0)?;
    }
    Ok(scratch)
}

fn endpoint(disk: Disk, axis: usize, side: usize, source: usize) -> (i64, usize, usize) {
    // 两个 i32 倍增并与 u32 相加减，仍在 i64 以内。
    let center = [disk.center.x(), disk.center.y()][axis];
    let diameter = i64::from(disk.diameter_nm);
    let offset = if side == 0 { -diameter } else { diameter };
    (2 * i64::from(center) + offset, side, source)
}
