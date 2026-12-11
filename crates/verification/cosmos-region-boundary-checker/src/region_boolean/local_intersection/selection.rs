use super::perforated;
use crate::{
    PublishedRegion, PublishedRegionWalk,
    error::{capacity_error, observe, rejected, require},
    publication::separate::bounds::Bounds,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::RegionComponentKind::{Exterior, Interior};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::{mem::size_of, ptr};

const MIN_LARGE_EDGES: usize = 128;
const MAX_WINDOW_EDGES: usize = 64;
const MAX_RETAINED_EDGES: usize = 64;

/// 候选按实际大侧的原游走号单调排列，每项保留完整游走。
pub(super) struct Selection<'a, 'l> {
    inputs: [&'a PublishedRegion; 2],
    ledger: &'l ResourceLedger,
    large: usize,
    window_box: Bounds,
    walks: BudgetedScratch<'l, usize>,
    retained_edges: usize,
}

/// 该见证只借当前调用已核对的候选和实际发布对象。
pub(super) struct CheckedSelection<'s, 'a> {
    large: usize,
    inputs: [&'a PublishedRegion; 2],
    walks: &'s [usize],
    retained_edges: usize,
    ledger: &'s ResourceLedger,
}

impl<'s, 'a> CheckedSelection<'s, 'a> {
    pub(super) fn large(&self) -> usize { self.large }
    pub(super) fn inputs(&self) -> [&'a PublishedRegion; 2] { self.inputs }
    pub(super) fn walks(&self) -> &'s [usize] { self.walks }
    pub(super) fn retained_edges(&self) -> usize { self.retained_edges }
    pub(super) fn ledger(&self) -> &'s ResourceLedger { self.ledger }
}

/// @brief 用计数判断局部排列是否可能划算，供选路与固定费共用。
/// @complexity O(1) 时间和存储。不读大侧几何，不申请，不改变有效输入域。
pub(super) fn large_role(inputs: [&PublishedRegion; 2]) -> Option<usize> {
    let [a, b] = inputs.map(PublishedRegion::edge_count);
    let large = usize::from(b > a);
    let [large_edges, window_edges] = if large == 0 { [a, b] } else { [b, a] };
    let main = inputs[large];
    (large_edges >= MIN_LARGE_EDGES && (1..=MAX_WINDOW_EDGES).contains(&window_edges)
        && main.component_count().checked_sub(1) == Some(main.walk_count())).then_some(large)
}

impl<'a, 'l> Selection<'a, 'l> {
    /// @brief 按完整闭游走外包选择保留的材料或孔环。闭盒相交或接触均保留。
    /// @pre 输入是同次调用已发布的区域，账目登记了原输入和固定费。
    /// @return 窄幅值资格不足、含孔拓扑超出资格或超过保留量时返回 None，错误原样退出。
    /// @complexity O(E) 定宽几何操作。E 为两侧边数，保留量至多 64 边且不超过大侧四分之一。
    /// @thread_safety 只读发布结果，候选槽由调用的唯一账目拥有。
    pub(super) fn plan(
        inputs: [&'a PublishedRegion; 2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Option<Self>> {
        let Some(large) = large_role(inputs) else { return Ok(None); };
        observe(cancel)?;
        let [source, window] = [inputs[large], inputs[1 - large]];
        let exterior = source.component(0).ok_or_else(rejected)?;
        let has_holes = exterior.member_count() != source.edge_count();
        if has_holes && !perforated::admits(source)? { return Ok(None); }
        let Some(window_box) = enclose(window, 0..window.edge_count(), cancel)? else { return Ok(None); };
        let keep_limit = MAX_RETAINED_EDGES.min(source.edge_count() / 4);
        let mut walks = BudgetedScratch::try_allocate(ledger, keep_limit.min(source.walk_count()))?;
        let mut retained_edges = 0usize;
        for id in 0..source.walk_count() {
            observe(cancel)?;
            let (walk, keep) = if has_holes {
                let walk = source.walk(id).ok_or_else(rejected)?;
                let Some(keep) = perforated::plan_ring(source, id, &walk, window_box, cancel)? else { return Ok(None); };
                (walk, keep)
            } else {
                let Some(walk) = interior_walk(source, id)? else { return Ok(None); };
                let Some(bounds) = enclose(source, walk.edges(), cancel)? else { return Ok(None); };
                (walk, !bounds.separate(window_box))
            };
            if keep {
                retained_edges = retained_edges.checked_add(walk.edge_count()).ok_or_else(capacity_error)?;
                if retained_edges > keep_limit { return Ok(None); }
                walks.push(id)?;
            }
        }
        Ok(Some(Self { inputs, ledger, large, window_box, walks, retained_edges }))
    }

    /// @brief 核对实际左右持有者、完整大侧分量、保留原游走与每一处排除。
    /// @post 每个省去的完整闭游走及其有界内部均在窗口闭盒的同一轴同一侧严格分离。
    /// 含孔侧完整保留外壳。填回远孔后，窗口的某个开邻域内材料相同，正则交因此相同。
    /// 含窗却无边界交、与窗闭盒相接的孔仍须保留。
    /// @complexity O(E) 时间和 O(1) 附加存储。按原游走和边观察取消。
    pub(super) fn verify(
        &self, inputs: [&'a PublishedRegion; 2], cancel: CancellationToken<'_>,
    ) -> Result<CheckedSelection<'_, 'a>> {
        observe(cancel)?;
        require(self.inputs.into_iter().zip(inputs).all(|(bound, actual)| ptr::eq(bound, actual))
            && large_role(inputs) == Some(self.large))?;
        let [source, window] = [inputs[self.large], inputs[1 - self.large]];
        for id in 0..window.edge_count() {
            observe(cancel)?;
            let edge = window.edge(id).ok_or_else(rejected)?;
            self.window_box.verify_edge(window, &edge)?;
        }
        let exterior = source.component(0).ok_or_else(rejected)?;
        require(exterior.kind == Exterior)?;
        let shell = if exterior.member_count() == source.edge_count() {
            None
        } else {
            Some(perforated::checked_shell(source, cancel)?)
        };

        let mut remaining = self.walks.as_slice();
        let (mut visited_edges, mut retained_edges) = (0usize, 0usize);
        for walk_id in 0..source.walk_count() {
            observe(cancel)?;
            let keep = remaining.first() == Some(&walk_id);
            let (walk, right) = if let Some(shell) = shell {
                require(walk_id != shell || keep)?;
                let walk = source.walk(walk_id).ok_or_else(rejected)?;
                let first = source.edge(walk.edge(0).ok_or_else(rejected)?).ok_or_else(rejected)?;
                require(walk.left_component == perforated::MATERIAL && (first.right_component == 0) == (walk_id == shell))?;
                (walk, first.right_component)
            } else {
                (interior_walk(source, walk_id)?.ok_or_else(rejected)?, 0)
            };
            if keep {
                retained_edges = retained_edges.checked_add(walk.edge_count()).ok_or_else(capacity_error)?;
                remaining = &remaining[1..];
            }
            visited_edges = visited_edges.checked_add(walk.edge_count()).ok_or_else(capacity_error)?;
            let mut common = 0b1111;
            let first = walk.edge(0).ok_or_else(rejected)?;
            for (position, id) in walk.edges().enumerate() {
                observe(cancel)?;
                let edge = source.edge(id).ok_or_else(rejected)?;
                require(edge.walk == walk_id && edge.left_component == walk.left_component && edge.right_component == right
                    && (position == 0 || id != first)
                    && edge.successor == walk.edge(position + 1).unwrap_or(first))?;
                if !keep && common != 0 {
                    common &= self.window_box.strict_sides(source, &edge)?;
                }
            }
            require(keep || common != 0)?;
        }
        require(remaining.is_empty() && visited_edges == source.edge_count() && retained_edges == self.retained_edges
            && retained_edges <= MAX_RETAINED_EDGES.min(source.edge_count() / 4))?;
        Ok(CheckedSelection { inputs, large: self.large, walks: self.walks.as_slice(), retained_edges, ledger: self.ledger })
    }
}

/// 发布目录的内部分量成员只列左侧游走。一游走一内部分量加上总数条件排除了孔。
fn interior_walk(source: &PublishedRegion, id: usize) -> Result<Option<PublishedRegionWalk<'_>>> {
    let walk = source.walk(id).ok_or_else(rejected)?;
    let inner = source.component(walk.left_component).ok_or_else(rejected)?;
    Ok((inner.kind == Interior && inner.member_count() == 1 && inner.member(0) == Some(id)).then_some(walk))
}

fn enclose(
    source: &PublishedRegion, ids: impl Iterator<Item = usize>, cancel: CancellationToken<'_>,
) -> Result<Option<Bounds>> {
    let mut bounds: Option<Bounds> = None;
    for id in ids {
        observe(cancel)?;
        let edge = source.edge(id).ok_or_else(rejected)?;
        let Some(next) = Bounds::for_edge(source, &edge)? else { return Ok(None); };
        if let Some(bounds) = &mut bounds { bounds.include(next); } else { bounds = Some(next); }
    }
    Ok(bounds)
}

/// 筛选及独立验证使用的固定借用、冻结解码和定宽比较控制。保留游走槽另计。
pub(super) fn control_bytes() -> usize {
    perforated::control_bytes() + size_of::<(
        [Selection<'_, '_>; 3], [CheckedSelection<'_, '_>; 3], [Result<Option<Selection<'_, '_>>>; 2],
        [BudgetedScratch<'_, usize>; 3], [Bounds; 8], [Option<Bounds>; 6], [CancellationToken<'_>; 8],
        [crate::PublishedRegionEdge<'_>; 5], [PublishedRegionWalk<'_>; 4],
        [crate::PublishedRegionComponent<'_>; 3], [crate::RegionPoint<'_>; 4],
        [crate::RegionCoordinate<'_>; 8], [crate::RegionRational<'_>; 16], [usize; 42], [i128; 16], [u64; 18],
        [Result<()>; 6], [&[usize]; 3],
    )>()
}

#[cfg(test)]
#[path = "selection_tests.rs"]
mod tests;
