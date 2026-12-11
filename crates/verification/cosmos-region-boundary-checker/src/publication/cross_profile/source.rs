use crate::{PublishedRegion, PublishedRegionGeometry, error::{observe, rejected}, publication::window::source::{parts, point}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ArcDirection::Clockwise;
use cosmos_region_boundary::{RegionComponentKind::{Exterior, Hole, Interior}, cross_profile::{
    Contour, Curve, DirectedEdge, Projection, recognize_contour, validate_projection,
}, window_clip::ClipRational as Q};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) struct Source<'a> {
    shells: BudgetedScratch<'a, Contour>,
    holes: BudgetedScratch<'a, Contour>,
}

impl Source<'_> {
    pub fn projection(&self) -> Projection<'_> { Projection { shells: self.shells.as_slice(), holes: self.holes.as_slice() } }
}

/// @brief 完整读取真实区域的材料游走、载体和左右分量，再导出受限投影。
/// @pre 两份发布目录已由签发链保护。这里逐边确认投影资格、闭合与实际归属。
/// @complexity W 个真实游走和 E 个边，受限轮廓时间 O(E+W log W)，暂存 O(W)。
pub(super) fn read<'l>(
    source: &PublishedRegion, input: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<Source<'l>>> {
    let mut shell_count = 0;
    let mut edge_count = 0usize;
    for i in 0..source.walk_count() {
        observe(cancel)?;
        let walk = source.walk(i).ok_or_else(rejected)?;
        if !matches!(walk.edge_count(), 2 | 4) { return Ok(None); }
        let first = source.edge(walk.edge(0).ok_or_else(rejected)?).ok_or_else(rejected)?;
        let side = source.component(first.right_component).ok_or_else(rejected)?;
        match side.kind {
            Exterior => shell_count += 1,
            Hole if walk.edge_count() == 2 => (),
            _ => return Ok(None),
        }
        edge_count += walk.edge_count();
    }
    if source.edge_count() != edge_count { return Ok(None); }
    let mut shells = BudgetedScratch::try_allocate(ledger, shell_count)?;
    let mut holes = BudgetedScratch::try_allocate(ledger, source.walk_count() - shell_count)?;
    for i in 0..source.walk_count() {
        observe(cancel)?;
        let walk = source.walk(i).ok_or_else(rejected)?;
        let first = source.edge(walk.edge(0).ok_or_else(rejected)?).ok_or_else(rejected)?;
        let left = source.component(walk.left_component).ok_or_else(rejected)?;
        let right = source.component(first.right_component).ok_or_else(rejected)?;
        if left.kind != Interior { return Ok(None); }
        let mut edges = [DirectedEdge { source: [0; 2], curve: Curve::Line([Q::ZERO; 3]), endpoints: [[Q::ZERO; 2]; 2], clockwise: false }; 4];
        for (j, id) in walk.edges().enumerate() {
            let edge = source.edge(id).ok_or_else(rejected)?;
            let successor_id = walk.edge((j + 1) % walk.edge_count()).ok_or_else(rejected)?;
            let successor = source.edge(successor_id).ok_or_else(rejected)?;
            if edge.walk != i || edge.left_component != walk.left_component || edge.right_component != first.right_component
                || edge.successor != successor_id || edge.endpoints[1] != successor.endpoints[0] { return Ok(None); }
            let [p, q] = edge.endpoints;
            let (Some(p), Some(q), Some((curve, clockwise))) = (point(source, p)?, point(source, q)?, geometry(edge.geometry)) else {
                return Ok(None);
            };
            edges[j] = DirectedEdge { source: [input, id], curve, endpoints: [p, q], clockwise };
        }
        let hole = right.kind == Hole;
        let Some(contour) = recognize_contour(&edges[..walk.edge_count()], hole) else { return Ok(None); };
        if hole { holes.push(contour)?; } else { shells.push(contour)?; }
    }
    if !validate_projection(shells.as_mut_slice(), holes.as_mut_slice(), cancel)? { return Ok(None); }
    Ok(Some(Source { shells, holes }))
}

pub(super) fn geometry(geometry: PublishedRegionGeometry<'_>) -> Option<(Curve, bool)> {
    let get = |value| {
        let [n, d] = parts(value)?;
        Q::new(n.into(), d.into())
    };
    Some(match geometry {
        PublishedRegionGeometry::Segment { a, b, c } => (Curve::Line([get(a)?, get(b)?, get(c)?]), false),
        PublishedRegionGeometry::Arc { h, k, radius_squared, direction } => (
            Curve::Circle([get(h)?, get(k)?, get(radius_squared)?]), matches!(direction, Clockwise),
        ),
    })
}
