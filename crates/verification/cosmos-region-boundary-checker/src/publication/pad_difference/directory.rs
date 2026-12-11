use super::{
    order::{Order, Origin}, plan::Plan, slots::{MISSING, filled},
    super::{PublishedRegionEdge, PublishedRegionGeometry, payload::Payload, separate::compare::Keys, shape::Shape},
};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection::{Clockwise, Counterclockwise}, try_sort};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) struct Directory<'l> {
    pub(super) points: Order<'l>,
    pub(super) edges: Order<'l>,
    pub(super) walks: Order<'l>,
    pub(super) material: BudgetedScratch<'l, usize>,
    pub(super) hole: BudgetedScratch<'l, usize>,
    pub(super) members: BudgetedScratch<'l, [usize; 2]>,
}

impl<'l> Directory<'l> {
    /// @brief 仅给存活壳和反向孔壁重排点、边、游走及分量编号。
    /// @post 内部分量按最早成员游走编号，允许孔环先于外壳。孔按最早成员边编号。
    /// @complexity O(N log(N+1)) 次键比较，N 为输入点边和游走总量，O(N) 编号槽。
    pub(super) fn build(
        sources: &[Payload<'_>; 2], plan: &Plan<'_, '_>, shape: Shape, keys: &mut Keys<'_, '_>,
        ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let mut points = BudgetedScratch::try_allocate(ledger, shape.points)?;
        let mut edges = BudgetedScratch::try_allocate(ledger, shape.edges)?;
        for (side, source) in sources.iter().enumerate() {
            for (id, &walk) in plan.layers[side].point_walks.as_slice().iter().enumerate() {
                observe(cancel)?;
                if plan.material(side, walk)?.is_some() { points.push(Origin { side, id })?; }
            }
            for id in 0..source.shape.edges {
                observe(cancel)?;
                if plan.material(side, source.edge(id)?.walk)?.is_some() { edges.push(Origin { side, id })?; }
            }
        }
        try_sort(points.as_mut_slice(), |a, b| {
            observe(cancel)?;
            if a.side == b.side { return Ok(a.id.cmp(&b.id)); }
            keys.points(sources[a.side].point(a.id)?, sources[b.side].point(b.id)?)
        })?;
        let points = Order::build(points, sources.each_ref().map(|s| s.shape.points), shape.points, ledger, cancel)?;
        try_sort(edges.as_mut_slice(), |&a, &b| {
            observe(cancel)?;
            if a.side == 0 && b.side == 0 { return Ok(a.id.cmp(&b.id)); }
            if a.side == 1 && b.side == 1 {
                let source = &sources[1];
                let [e, f] = [source.edge(a.id)?, source.edge(b.id)?];
                if plan.layers[1].get(e.walk)?.is_disk() && plan.layers[1].get(f.walk)?.is_disk() {
                    // 同载体的两条互补弧反向后，以另一条原边的端点顺序比较。
                    return Ok(e.successor.cmp(&f.successor));
                }
            }
            let [p, q] = [oriented_edge(sources, a)?, oriented_edge(sources, b)?];
            let endpoints = [map_points(&points, a.side, p.endpoints)?, map_points(&points, b.side, q.endpoints)?];
            keys.edges([&p, &q], endpoints)
        })?;
        let edges = Order::build(edges, sources.each_ref().map(|s| s.shape.edges), shape.edges, ledger, cancel)?;
        let mut walks = BudgetedScratch::try_allocate(ledger, shape.walks)?;
        for (stable, &Origin { side, id }) in edges.origins.as_slice().iter().enumerate() {
            observe(cancel)?;
            let edge = sources[side].edge(id)?;
            if stable < edges.stable(side, edge.successor)? { walks.push(Origin { side, id: edge.walk })?; }
        }
        let walks = Order::build(walks, sources.each_ref().map(|s| s.shape.walks), shape.walks, ledger, cancel)?;
        let mut material = filled(ledger, plan.layers[0].len(), MISSING, cancel)?;
        let mut hole = filled(ledger, plan.layers[1].len(), MISSING, cancel)?;
        let mut members = BudgetedScratch::try_allocate(ledger, shape.walks)?;
        let mut next_material = 1;
        let mut next_hole = 1 + plan.materials;
        for (stable, &Origin { side, id }) in walks.origins.as_slice().iter().enumerate() {
            observe(cancel)?;
            let owner = plan.material(side, id)?.ok_or_else(rejected)?;
            let component = material.as_mut_slice().get_mut(owner).ok_or_else(rejected)?;
            if *component == MISSING {
                *component = next_material;
                next_material += 1;
            }
            members.push([*component, stable])?;
            if side == 1 {
                hole.as_mut_slice()[id] = next_hole;
                next_hole += 1;
            }
        }
        require(next_material == 1 + plan.materials && next_hole == shape.components)?;
        try_sort(members.as_mut_slice(), |a, b| { observe(cancel)?; Ok(a.cmp(b)) })?;
        Ok(Self { points, edges, walks, material, hole, members })
    }

    pub(super) fn left(&self, plan: &Plan<'_, '_>, side: usize, walk: usize) -> Result<usize> {
        let owner = plan.material(side, walk)?.ok_or_else(rejected)?;
        let rank = *self.material.as_slice().get(owner).ok_or_else(rejected)?;
        require(rank != MISSING)?;
        Ok(rank)
    }
}

pub(super) fn map_points(points: &Order<'_>, side: usize, [a, b]: [usize; 2]) -> Result<[usize; 2]> {
    Ok([points.stable(side, a)?, points.stable(side, b)?])
}

pub(super) fn oriented_edge<'a>(sources: &[Payload<'a>; 2], Origin { side, id }: Origin) -> Result<PublishedRegionEdge<'a>> {
    let mut edge = sources[side].edge(id)?;
    if side == 1 {
        let PublishedRegionGeometry::Arc { h, k, radius_squared, direction: Counterclockwise } = edge.geometry
            else { return Err(rejected()); };
        edge.geometry = PublishedRegionGeometry::Arc { h, k, radius_squared, direction: Clockwise };
        edge.endpoints.swap(0, 1);
    }
    Ok(edge)
}
