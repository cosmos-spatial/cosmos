use super::{super::circle_boxes::morton, xy};
use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::try_sort;
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::mem::size_of;

type Bounds = [i32; 3];
const EMPTY: Bounds = [i32::MAX, i32::MIN, i32::MIN];

#[derive(Clone, Copy)]
struct Edge {
    start: [i32; 2],
    end: [i32; 2],
    key: u64,
}

pub(super) struct EdgeTree<'a> {
    edges: BudgetedScratch<'a, Edge>,
    nodes: BudgetedScratch<'a, Bounds>,
    width: usize,
}

type Pending = [usize; usize::BITS as usize];

pub(super) fn control_bytes() -> u64 {
    size_of::<([BudgetedScratch<'_, Edge>; 4], [BudgetedScratch<'_, Bounds>; 4], [EdgeTree<'_>; 3],
        Pending, [Edge; 6], [Bounds; 12], [usize; 40], [[i32; 2]; 16])>() as u64
}

impl<'a> EdgeTree<'a> {
    /// @brief 用按中点排序的边建立调用内闭盒树。
    /// @pre count 为全部有效原边数且非零，所有顶点满足 P0。
    /// @post 叶子一一对应有向原边，中间节点合并子树最小/最大 y 和最大 x。
    /// @complexity E 条原边，时间 O(E log(E+1))，定长槽 O(E)，无递归和共享状态。
    pub(super) fn build(
        contours: &[&[Point]], count: usize, ledger: &'a ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let width = count.checked_next_power_of_two().ok_or_else(capacity_error)?;
        let capacity = width.checked_mul(2).ok_or_else(capacity_error)?;
        let mut edges = BudgetedScratch::try_allocate(ledger, count)?;
        for ring in contours {
            observe(cancel)?;
            let mut start = xy(ring[ring.len() - 1]);
            for &vertex in *ring {
                observe(cancel)?;
                let end = xy(vertex);
                // P0 两端的和落在 i32 内。中点只决定排列，节点边界使用原坐标。
                let key = morton(core::array::from_fn(|axis| (start[axis] + end[axis]) / 2));
                edges.push(Edge { start, end, key })?;
                start = end;
            }
        }
        let mut nodes = BudgetedScratch::try_allocate(ledger, capacity)?;
        for _ in 0..capacity {
            observe(cancel)?;
            nodes.push(EMPTY)?;
        }
        let ordered = edges.as_mut_slice();
        try_sort(ordered, |a, b| { observe(cancel)?; Ok(a.key.cmp(&b.key)) })?;
        let boxes = nodes.as_mut_slice();
        for (bounds, Edge { start, end, .. }) in boxes[width..].iter_mut().zip(ordered) {
            observe(cancel)?;
            *bounds = [start[1].min(end[1]), start[1].max(end[1]), start[0].max(end[0])];
        }
        for i in (1..width).rev() {
            observe(cancel)?;
            let [a, b] = [boxes[2 * i], boxes[2 * i + 1]];
            boxes[i] = [a[0].min(b[0]), a[1].max(b[1]), a[2].max(b[2])];
        }
        Ok(Self { edges, nodes, width })
    }

    /// @brief 枚举与向右闭射线有相交可能的原边，各叶至多一次。
    /// @note 闭区间保留上端和水平重边。微扰不可能把严格排除的整数区间端点移回候选。
    /// @complexity O(V) 节点访问，V 为本次实际节点数，固定栈至多 usize::BITS 个索引。
    pub(super) fn for_ray(
        &self, [x, y]: [i32; 2], cancel: CancellationToken<'_>,
        mut visit: impl FnMut([i32; 2], [i32; 2]) -> Result<()>,
    ) -> Result<()> {
        let mut pending: Pending = [0; usize::BITS as usize];
        pending[0] = 1;
        let mut used = 1;
        let bounds = self.nodes.as_slice();
        let edges = self.edges.as_slice();
        while used != 0 {
            observe(cancel)?;
            used -= 1;
            let node = pending[used];
            let [lo_y, hi_y, hi_x] = bounds[node];
            if y < lo_y || y > hi_y || x > hi_x { continue; }
            if node < self.width {
                // 每层最多留一个兄弟，checked_mul(2) 已保证栈深小于 usize 位宽。
                pending[used] = 2 * node;
                pending[used + 1] = 2 * node + 1;
                used += 2;
            } else {
                let edge = edges[node - self.width];
                visit(edge.start, edge.end)?;
            }
        }
        Ok(())
    }
}
