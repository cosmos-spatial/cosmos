use super::{geometry::Geometry, storage::ProbeEdgeSlot};
use crate::{event_merge::sort::try_sort, fragment_candidates::tree, overlap_preflight::observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::RationalRef;
use core::cmp::Ordering::{self, Equal, Greater, Less};

#[cfg(test)]
mod tests;

/// 静态 Y 闭区间树。按低端排序的叶保存高端的闭秩，内部节点保留最大秩。
/// 精确闭查询允许大小相等。没有对其他轴或实际载体成员作判断。
pub(super) struct Projection<'s> {
    edges: &'s [ProbeEdgeSlot],
    low: &'s [usize],
    high: &'s [usize],
    tree: &'s [usize],
}

impl<'s> Projection<'s> {
    /// @brief 用子边的精确 Y 闭区间构造静态最大秩树。
    /// @pre E 为子边数，排列和树分别使用容量规划已受检的精确前缀。
    /// @complexity 两次排序共 O(E log(E+1)) 次精确比较，填树至多 E−1 次
    /// 额外精确比较及 O(E) 次整数操作。只使用既有槽和常量控制空间。
    /// @return 精确比较或取消错误原传，失败时暂存可部分改写。
    pub(super) fn build(
        edges: &'s [ProbeEdgeSlot],
        order: &'s mut [usize],
        tree: &'s mut [usize],
        geom: &mut Geometry<'_, '_>,
    ) -> Result<Self> {
        let (low, high) = order.split_at_mut(edges.len());
        for (id, (low, high)) in low.iter_mut().zip(high.iter_mut()).enumerate() {
            observe(geom.cancel)?;
            *low = id;
            *high = id;
        }
        for (axis, order) in [&mut *low, &mut *high].into_iter().enumerate() {
            try_sort(order, |&a, &b| {
                geom.bound_y_order(edges[a].y[axis].0, edges[b].y[axis].0)
            })?;
        }
        build_tree(low, high, tree, geom.cancel, |a, b| {
            geom.bound_y_order(edges[a].y[1].0, edges[b].y[1].0)
        })?;
        Ok(Self {
            edges,
            low,
            high,
            tree,
        })
    }

    /// O(log(E+1)) 次精确比较和 O((J+1)log(E+1)) 个树步骤，J 为 Y 投影相交数。
    pub(super) fn visit(
        &self,
        geom: &mut Geometry<'_, '_>,
        lower: &RationalRef<'_, '_>,
        upper: &RationalRef<'_, '_>,
        mut emit: impl FnMut(usize, ProbeEdgeSlot, &mut Geometry<'_, '_>) -> Result<()>,
    ) -> Result<()> {
        if self.edges.is_empty() {
            return Ok(());
        }
        let first_high = partition(self.high, |&id| {
            Ok(geom.y_against(self.edges[id].y[1].0, lower)? == Less)
        })?;
        let end_low = partition(self.low, |&id| {
            Ok(geom.y_against(self.edges[id].y[0].0, upper)? != Greater)
        })?;
        tree::overlapping(self.tree, [first_high + 1, end_low], geom.cancel, |leaf| {
            let edge = self.low[leaf];
            emit(edge, self.edges[edge], geom)
        })
    }
}

/// @pre 两个排列分别依精确低端和高端非降排列同域 E 个边号。
/// 非空时树有已受检的 2W 槽，W 为不小于 E 的最小二次幂。空时三片均为空。
/// @post 每个实叶的高端闭秩为严格小于该高端的元素数加一，其余叶和槽 0 为零。
/// 每个内部节点是两个子节点的最大值。
/// @complexity 非空时恰有 E−1 次精确比较、O(W) 次整数操作，无独立暂存。
/// @thread_safety 三片来自同一批边，树槽由本次构造独占，失败后可重新构造。
fn build_tree(
    low: &[usize],
    high: &[usize],
    tree: &mut [usize],
    cancel: CancellationToken<'_>,
    mut order_high: impl FnMut(usize, usize) -> Result<Ordering>,
) -> Result<()> {
    let Some(&first) = high.first() else {
        return Ok(());
    };
    let width = tree.len() / 2;
    let (ranks, leaves) = tree.split_at_mut(width);
    observe(cancel)?;
    // 精确相等的高端连续，组首的一基位置就是整组的闭秩。
    let mut rank = 1;
    ranks[first] = rank;
    for (offset, pair) in high.windows(2).enumerate() {
        observe(cancel)?;
        if order_high(pair[0], pair[1])? != Equal {
            rank = offset + 2;
        }
        ranks[pair[1]] = rank;
    }
    // 全部实叶已取得秩后，前半区的临时边号索引即可被父节点覆盖。
    let (occupied, padding) = leaves.split_at_mut(low.len());
    for (slot, &edge) in occupied.iter_mut().zip(low) {
        observe(cancel)?;
        *slot = ranks[edge];
    }
    for slot in padding {
        observe(cancel)?;
        *slot = 0;
    }
    // 对 parent ∈ [1, W)，子节点索引不超过 2W−1，且均已物化。
    for parent in (1..width).rev() {
        observe(cancel)?;
        tree[parent] = tree[2 * parent].max(tree[2 * parent + 1]);
    }
    tree[0] = 0;
    Ok(())
}

pub(super) fn partition<T>(
    sorted: &[T],
    mut before: impl FnMut(&T) -> Result<bool>,
) -> Result<usize> {
    let (mut first, mut end) = (0, sorted.len());
    while first < end {
        let middle = first + (end - first) / 2;
        if before(&sorted[middle])? {
            first = middle + 1;
        } else {
            end = middle;
        }
    }
    Ok(first)
}
