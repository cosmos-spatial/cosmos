use super::super::separate::bounds::Bounds;
use crate::{PublishedRegion, PublishedRegionComponent, RegionPointLocation, error::{capacity_error, observe, rejected, require},
    point_location::scan_edges};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{HorizontalWorkspace, HorizontalWorkspaceCapacity, try_sort};
use cosmos_region_boundary::RegionComponentKind;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering::{Greater, Less};

#[derive(Clone, Copy)]
struct Node {
    bounds: Bounds,
    id: usize,
}

/// 位置索引只保存闭盒和分量号，真实边和右侧归属始终从该已发布源读取。
pub(super) struct Components<'l> {
    tree: BudgetedScratch<'l, Option<Node>>,
    width: usize,
    visits: usize,
}

pub(super) struct Rays<'l> {
    words: BudgetedScratch<'l, u32>,
    plan: HorizontalWorkspaceCapacity,
}

impl<'l> Rays<'l> {
    pub(super) fn new(bits: u64, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<Self> {
        let plan = HorizontalWorkspaceCapacity::new(bits)?;
        let words = BudgetedScratch::try_allocate_filled(ledger, plan.words(), 0, cancel)?;
        Ok(Self { words, plan })
    }

    pub(super) fn in_hole(
        &mut self, source: &PublishedRegion, index: usize, q: [i32; 2], checked: bool, cancel: CancellationToken<'_>,
    ) -> Result<bool> {
        let component = hole(source, index)?;
        let mut workspace = HorizontalWorkspace::new(self.words.as_mut_slice(), &self.plan, cancel)?;
        let sweep = if checked { Greater } else { Less };
        Ok(scan_edges(source, component.members(), q, sweep, &mut workspace, cancel)? == RegionPointLocation::Interior)
    }
}

pub(super) fn hole(source: &PublishedRegion, id: usize) -> Result<PublishedRegionComponent<'_>> {
    let component = source.component(id).ok_or_else(rejected)?;
    require(component.kind == RegionComponentKind::Hole && component.member_count() != 0)?;
    Ok(component)
}

impl<'l> Components<'l> {
    /// @brief 为可窄幅独立验证的全部孔右邻边建立闭盒层次。
    /// @pre 源是已签发的普通区域，不同补分量的开内部不交。
    /// @post 每个叶完整覆盖一个真实孔。不能核对盒的孔仍由全边回退覆盖。
    /// @complexity E 为边数、C 为分量数，O(E+C log(C+1)) 时间与 O(C) 暂存。
    pub(super) fn new(
        source: &PublishedRegion, queries: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let mut leaves = BudgetedScratch::try_allocate(ledger, source.component_count())?;
        for id in 1..source.component_count() {
            observe(cancel)?;
            let component = source.component(id).ok_or_else(rejected)?;
            if component.kind != RegionComponentKind::Hole { continue; }
            let mut bounds: Option<Bounds> = None;
            for edge in component.members() {
                observe(cancel)?;
                let edge = source.edge(edge).ok_or_else(rejected)?;
                require(edge.right_component == id)?;
                let Some(current) = Bounds::for_edge(source, &edge)? else { bounds = None; break; };
                if let Some(bound) = &mut bounds { bound.include(current); } else { bounds = Some(current); }
            }
            if let Some(bounds) = bounds {
                for edge in component.members() {
                    observe(cancel)?;
                    let edge = source.edge(edge).ok_or_else(rejected)?;
                    bounds.verify_edge(source, &edge)?;
                }
                leaves.push(Node { bounds, id })?;
            }
        }
        let leaves = leaves.as_mut_slice();
        try_sort(leaves, |a, b| {
            observe(cancel)?;
            let key = |n: &Node| [n.bounds.midpoint(0), n.bounds.midpoint(1)];
            Ok(key(a).cmp(&key(b)).then(a.id.cmp(&b.id)))
        })?;
        let width = leaves.len().checked_next_power_of_two().ok_or_else(capacity_error)?;
        let capacity = width.checked_mul(2).ok_or_else(capacity_error)?;
        let mut tree = BudgetedScratch::try_allocate(ledger, capacity)?;
        for i in 0..capacity {
            observe(cancel)?;
            tree.push(i.checked_sub(width).and_then(|j| leaves.get(j)).copied())?;
        }
        let nodes = tree.as_mut_slice();
        for i in (1..width).rev() {
            observe(cancel)?;
            nodes[i] = match (nodes[2 * i], nodes[2 * i + 1]) {
                (Some(a), Some(b)) => {
                    let mut bounds = a.bounds;
                    bounds.include(b.bounds);
                    Some(Node { bounds, id: 0 })
                }
                (a, b) => a.or(b),
            };
        }
        let visits = queries.checked_add(leaves.len()).and_then(|n| n.checked_mul(64)).ok_or_else(capacity_error)?;
        Ok(Self { tree, width, visits })
    }

    /// 导航只产生孔候选。至少一个真实孔闭边的穿越奇偶证明 Q 在该孔开内部后才允许限域。
    /// 按整个批次限制节点访问；耗尽或未确认时交全边路径，避免猜测补分量。
    pub(super) fn query(
        &mut self, source: &PublishedRegion, q: [i32; 2], rays: &mut Rays<'_>, cancel: CancellationToken<'_>,
    ) -> Result<Option<usize>> {
        let mut pending = [0; usize::BITS as usize];
        pending[0] = 1usize;
        let mut len = 1;
        while len != 0 {
            observe(cancel)?;
            if self.visits == 0 { break; }
            self.visits -= 1;
            len -= 1;
            let i = pending[len];
            let Some(node) = self.tree.as_slice()[i] else { continue; };
            if !node.bounds.contains(q) { continue; }
            if i < self.width {
                pending[len] = 2 * i;
                pending[len + 1] = 2 * i + 1;
                len += 2;
            } else if rays.in_hole(source, node.id, q, false, cancel)? {
                return Ok(Some(node.id));
            }
        }
        Ok(None)
    }
}

pub(super) fn control() -> u64 {
    core::mem::size_of::<([Node; 12], [Option<Node>; 12], [usize; usize::BITS as usize],
        [BudgetedScratch<'_, Node>; 3], [BudgetedScratch<'_, Option<Node>>; 3],
        [HorizontalWorkspace<'_, '_>; 3], [HorizontalWorkspaceCapacity; 3],
        [PublishedRegionComponent<'_>; 6], [crate::PublishedRegionEdge<'_>; 6])>() as u64
}
