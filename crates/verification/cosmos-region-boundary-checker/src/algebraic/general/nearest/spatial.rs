//! 保守轴盒引导双树遍历。任何不可包围的轴都只失去剪枝资格。
use super::{DistanceSource, Search, candidates, witness};
use crate::algebraic::general::{buffer::filled, numbers::coordinate_bounds};
use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::QuadraticInputLimbs;
use cosmos_numeric::QuadraticBranch;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

#[derive(Clone, Copy, Default)]
pub(in crate::algebraic::general) struct Bounds(pub(in crate::algebraic::general) [Option<[i64; 2]>; 2]);

impl Bounds {
    pub(in crate::algebraic::general) fn separate(self, other: Self) -> bool {
        self.0.into_iter().zip(other.0).any(|pair| match pair {
            (Some([a, b]), Some([c, d])) => b < c || d < a,
            _ => false,
        })
    }

    fn ray_outside(self, point: Self) -> bool {
        let [x, y] = self.0;
        let [px, py] = point.0;
        (matches!((x, px), (Some([_, hi]), Some([lo, _])) if hi < lo))
            || matches!((y, py), (Some([lo, hi]), Some([a, b])) if hi < a || b < lo)
    }

    fn joined(self, other: Self) -> Self {
        Self(core::array::from_fn(|i| {
            let ([a, b], [c, d]) = (self.0[i]?, other.0[i]?);
            Some([a.min(c), b.max(d)])
        }))
    }

    /// 共用分母 2^48。仅供遍历顺序，未知轴的下界取零。
    fn lower(self, other: Self) -> Option<u128> {
        let gaps = core::array::from_fn::<_, 2, _>(|i| match (self.0[i], other.0[i]) {
            (Some([a, b]), Some([c, d])) => (i128::from(a) - i128::from(d)).max(i128::from(c) - i128::from(b)).max(0) as u128,
            _ => 0,
        });
        gaps[0].checked_mul(gaps[0])?.checked_add(gaps[1].checked_mul(gaps[1])?)
    }

    /// 将各轴已证明的分离平方从精确认证过的上界逐项扣除。缺少轴端时不增加下界。
    /// 上界恰耗尽时，该子树对最多提供并列点对。
    fn proves_prune(self, other: Self, upper: u128) -> bool {
        let mut remainder = upper;
        for (a, b) in self.0.into_iter().zip(other.0) {
            let (Some([a, b]), Some([c, d])) = (a, b) else { continue; };
            let (end, start) = if a <= c { (b, c) } else { (d, a) };
            let gap = (i128::from(start) - i128::from(end)).max(0) as u128;
            remainder = remainder.saturating_sub(gap * gap);
        }
        remainder == 0
    }
}

fn bound(source: DistanceSource<'_>, index: usize, cancel: CancellationToken<'_>) -> Result<Bounds> {
    if let DistanceSource::Point(p) = source {
        return Ok(Bounds([p.x(), p.y()].map(|x| Some([i64::from(x) << 24; 2]))));
    }
    if let Some(point) = source.exact_coordinates() { return Ok(Bounds(point.map(coordinate_bounds))); }
    let edge = source.edge(index, cancel)?;
    if edge.arc_direction.is_some() {
        let [h, k, rho] = edge.coefficients;
        // 以整圆的解析极径包住闭弧，保留可能超出端点包围盒的真实部分。
        return Ok(Bounds([h, k].map(|center| {
            let [lo, hi] = [QuadraticBranch::Negative, QuadraticBranch::Positive].map(|sign| {
                coordinate_bounds(QuadraticInputLimbs { center, radical: Some((sign, rho)) })
            });
            Some([lo?[0], hi?[1]])
        })));
    }
    Ok(Bounds(edge.endpoints[0].map(coordinate_bounds)).joined(Bounds(edge.endpoints[1].map(coordinate_bounds))))
}

/// @brief 确认两份完整闭几何的严格轴分离。有限闭材料在其全部真边的盒内。
pub(super) fn strictly_separated([a, b]: [DistanceSource<'_>; 2], cancel: CancellationToken<'_>) -> Result<bool> {
    fn envelope(source: DistanceSource<'_>, cancel: CancellationToken<'_>) -> Result<Bounds> {
        let mut result = bound(source, 0, cancel)?;
        for i in 1..source.count() { result = result.joined(bound(source, i, cancel)?); }
        Ok(result)
    }
    let [a, b] = [envelope(a, cancel)?, envelope(b, cancel)?];
    Ok(a.separate(b))
}

#[derive(Clone, Copy, Default)]
struct Node {
    bounds: Bounds,
    // 子树根的左右叶编号范围对应同一份定容重排；叶节点保存原边号。
    children: Option<[usize; 2]>,
    source_index: usize,
    count: usize,
}

pub(in crate::algebraic::general) struct Tree<'l> {
    nodes: BudgetedScratch<'l, Node>,
}

impl<'l> Tree<'l> {
    fn new(source: DistanceSource<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<Self> {
        Self::from_bounds(source.count(), ledger, cancel, |i| bound(source, i, cancel))
    }

    pub(in crate::algebraic::general) fn from_bounds(
        count: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>, mut bounds: impl FnMut(usize) -> Result<Bounds>,
    ) -> Result<Self> {
        let mut leaves = BudgetedScratch::try_allocate(ledger, count)?;
        for i in 0..count {
            observe(cancel)?;
            leaves.push(Node { bounds: bounds(i)?, source_index: i, count: 1, children: None })?;
        }
        let node_count = count.checked_mul(2).and_then(|n| n.checked_sub(1)).ok_or_else(capacity_error)?;
        let mut nodes = filled(ledger, node_count, Node::default(), cancel)?;
        build(leaves.as_mut_slice(), nodes.as_mut_slice(), ledger, cancel)?;
        Ok(Self { nodes })
    }

    fn node(&self, id: usize) -> Node { self.nodes.as_slice()[id] }

    pub(in crate::algebraic::general) fn bounds(&self) -> Bounds { self.node(0).bounds }

    /// @brief 用真值外包裁掉水平右射线不可能经过的子树。
    /// @complexity K 为实际访问节点，时间 O(K)，平衡树的前沿最多为机器字长加一。
    pub(in crate::algebraic::general) fn visit_ray(
        &self, point: Bounds, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
        mut visit: impl FnMut(usize) -> Result<bool>,
    ) -> Result<bool> {
        let mut pending = filled(ledger, usize::BITS as usize + 1, 0usize, cancel)?;
        let pending = pending.as_mut_slice();
        let mut count = 1;
        while count != 0 {
            observe(cancel)?;
            count -= 1;
            let node = self.node(pending[count]);
            if node.bounds.ray_outside(point) { continue; }
            if let Some(children) = node.children {
                pending.get_mut(count..count + 2).ok_or_else(capacity_error)?.copy_from_slice(&children);
                count += 2;
            } else if visit(node.source_index)? { return Ok(true); }
        }
        Ok(false)
    }
}

fn build(leaves: &mut [Node], nodes: &mut [Node], ledger: &ResourceLedger, cancel: CancellationToken<'_>) -> Result<()> {
    // 按下标范围二分，子节点编号严格大于父节点。空间上维护显式待办前缀，深度至多机器字长。
    let mut pending = filled(ledger, usize::BITS as usize + 1, [0; 4], cancel)?;
    let pending = pending.as_mut_slice();
    pending[0] = [0, 0, leaves.len(), 0];
    let (mut active, mut next) = (1, 1usize);
    while active > 0 {
        observe(cancel)?;
        active -= 1;
        let [index, start, end, axis] = pending[active];
        let count = end - start;
        if count == 1 {
            nodes[index] = leaves[start];
            continue;
        }
        let mid = start + count / 2;
        leaves[start..end].select_nth_unstable_by_key(mid - start, |node| {
            (node.bounds.0[axis].map(|[lo, hi]| i128::from(lo) + i128::from(hi)), node.source_index)
        });
        let [a, b] = [next, next.checked_add(1).ok_or_else(capacity_error)?];
        next = b.checked_add(1).ok_or_else(capacity_error)?;
        crate::error::require(next <= nodes.len())?;
        nodes[index] = Node { bounds: Bounds::default(), children: Some([a, b]), source_index: 0, count };
        let stack = pending.get_mut(active..active + 2).ok_or_else(capacity_error)?;
        stack.copy_from_slice(&[[b, mid, end, 1 - axis], [a, start, mid, 1 - axis]]);
        active += 2;
    }
    crate::error::require(next == nodes.len())?;
    for index in (0..nodes.len()).rev() {
        observe(cancel)?;
        if let Some([a, b]) = nodes[index].children {
            crate::error::require(index < a && a < b && nodes[a].count + nodes[b].count == nodes[index].count)?;
            nodes[index].bounds = nodes[a].bounds.joined(nodes[b].bounds);
        }
    }
    Ok(())
}

/// @brief 以已求得的见证点盒形成距离上界，同固定分母下计算闭盒分离下界。
/// @pre 坐标外包来自精确数值。两轴任一不具资格时保持精确全候选遍历。
fn upper(search: &Search<'_, '_>) -> Option<u128> {
    let [a, b] = search.pair?.points;
    let mut total = 0u128;
    for i in 0..2 {
        let [lo, hi] = a[i].bounds()?;
        let [from, to] = b[i].bounds()?;
        let d = (i128::from(lo) - i128::from(to)).unsigned_abs()
            .max((i128::from(hi) - i128::from(from)).unsigned_abs());
        total = total.checked_add(d.checked_mul(d)?)?;
    }
    Some(total)
}

/// @brief 双树分治直至叶对。若闭盒下界达到实见证上界，该对及其子孙可一起退出。
/// @complexity N、M 为两侧片段数，K 为实际访问节点对。建树 O(N log N+M log M)，
/// 搜索 O(K) 次盒计算与实际叶对的精确候选。重叠或未知盒可达 O(NM)，两树为 O(N+M)。
pub(super) fn search(sources: [DistanceSource<'_>; 2], search: &mut Search<'_, '_>) -> Result<()> {
    if sources.iter().all(|source| source.count() == 1) { return candidates::visit(search, sources, [0, 0]); }
    let cancel = search.scratch.eval.cancel;
    let ledger = search.scratch.eval.ledger;
    let [a, b] = [Tree::new(sources[0], ledger, cancel)?, Tree::new(sources[1], ledger, cancel)?];
    visit_pairs([&a, &b], ledger, cancel, |ids, best| {
        candidates::visit(search, sources, ids)?;
        if search.common { return Ok(true); }
        if let Some(candidate) = upper(search) {
            if best.is_none_or(|old| candidate < old) && witness::allows_upper(search, candidate)? {
                *best = Some(candidate);
                if candidate == 0 { return Ok(true); }
            }
        }
        Ok(false)
    })
}

pub(in crate::algebraic::general) fn visit_pairs(
    [a, b]: [&Tree<'_>; 2], ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    mut visit: impl FnMut([usize; 2], &mut Option<u128>) -> Result<bool>,
) -> Result<()> {
    let mut pending = filled(ledger, 2 * usize::BITS as usize + 2, [0; 2], cancel)?;
    let pending = pending.as_mut_slice();
    pending[0] = [0, 0];
    let mut count = 1;
    let mut best = None;
    while count > 0 {
        observe(cancel)?;
        count -= 1;
        let [i, j] = pending[count];
        let [x, y] = [a.node(i), b.node(j)];
        if let Some(upper) = best {
            if x.bounds.proves_prune(y.bounds, upper) { continue; }
        }
        let mut next = match (x.children, y.children) {
            (None, None) => {
                if visit([x.source_index, y.source_index], &mut best)? { break; }
                continue;
            }
            (Some([p, q]), None) => [[p, j], [q, j]],
            (None, Some([p, q])) => [[i, p], [i, q]],
            (Some([p, q]), Some(_)) if x.count >= y.count => [[p, j], [q, j]],
            (Some(_), Some([p, q])) => [[i, p], [i, q]],
        };
        let lower = next.map(|[p, q]| a.node(p).bounds.lower(b.node(q).bounds));
        if lower[0] < lower[1] { next.swap(0, 1); }
        pending.get_mut(count..count + 2).ok_or_else(capacity_error)?.copy_from_slice(&next);
        count += 2;
    }
    Ok(())
}
