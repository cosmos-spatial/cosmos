mod points;
mod topology;

use super::{Grid, GridExport, GridGeometry, capacity, inconsistent, observe,
    result::{ABSENT, Layout}, source::{Ends, RawEdge}};
use crate::{ArcDirection, CancellationToken, Result};
use cosmos_memory::BufferLayout;
use cosmos_region_boundary_checker::GridArithmetic;
use cosmos_runtime::{BudgetedBuffer, PreparedResult, ResourceLedger};
use core::mem::size_of;

pub(super) fn control_bytes() -> u64 {
    GridGeometry::frame_bytes() + points::control_bytes() + topology::control_bytes()
        + size_of::<([Grid; 4], [Layout; 8], [GridExport; 4], [PreparedResult<'_, u64>; 4],
            [Result<RawEdge<'_>>; 4], [CancellationToken<'_>; 4], [u64; 96])>() as u64
}

pub(super) fn prepare<'l>(
    grid: Grid, source: GridGeometry<'_>, cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<(Option<PreparedResult<'l, u64>>, Layout)> {
    let layout = plan(source, cancel)?;
    if layout.total == 0 { return Ok((None, layout)); }
    let mut candidate = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(layout.total as u64)?)?;
    let mut loan = candidate.loan();
    loan.fill_to(layout.total, 0, cancel)?;
    {
        let words = loan.as_mut_slice();
        let mut arithmetic = GridArithmetic::new(ledger, cancel);
        let staged = points::collect(grid, source, layout, &mut arithmetic, cancel, ledger)?;
        points::write(source, &staged, layout, words, &mut arithmetic, cancel, ledger)?;
        write_edges(grid, source, layout, words, staged.as_slice(), &mut arithmetic, cancel)?;
        topology::write(source, layout, words, cancel)?;
    }
    let frozen = candidate.freeze(layout.total).map_err(|(error, _owner)| error)?;
    let prepared = frozen.try_prepare_shared().map_err(|(error, _owner)| error)?;
    Ok((Some(prepared), layout))
}

fn plan(source: GridGeometry<'_>, cancel: CancellationToken<'_>) -> Result<Layout> {
    let base = source.point_count()?;
    let edges = source.edge_count();
    let mut points = base;
    let mut walks = 0;
    let mut components = 0;
    let mut members = 0usize;
    let mut subintervals = 0usize;
    let mut claims = 0usize;
    let mut sources = 0;
    if source.has_separate_edge_points() {
        points = points.checked_add(edges.checked_mul(2).ok_or_else(capacity)?).ok_or_else(capacity)?;
    }
    match source {
        GridGeometry::Region(region) => {
            walks = region.walk_count();
            components = region.component_count();
            for index in 0..components {
                observe(cancel)?;
                let n = region.component(index).ok_or_else(inconsistent)?.member_count();
                members = members.checked_add(n).ok_or_else(capacity)?;
            }
        }
        GridGeometry::AlgebraicRegion(region) => walks = region.boundary_walk_count(),
        GridGeometry::WireSet(wire) => {
            sources = wire.source_count();
            for edge in 0..edges {
                observe(cancel)?;
                let n = wire.edge(edge).ok_or_else(inconsistent)?.subinterval_count();
                subintervals = subintervals.checked_add(n).ok_or_else(capacity)?;
                for sub in 0..n {
                    observe(cancel)?;
                    let n = wire.subinterval(edge, sub).ok_or_else(inconsistent)?.sources().len();
                    claims = claims.checked_add(n).ok_or_else(capacity)?;
                }
            }
            points = points.checked_add(subintervals.checked_mul(2).ok_or_else(capacity)?).ok_or_else(capacity)?;
        }
        _ => {}
    }
    Layout::new([points, edges, walks, components, members, subintervals, claims, sources],
        matches!(source, GridGeometry::Region(_)))
}

fn write_edges(
    grid: Grid, source: GridGeometry<'_>, layout: Layout, words: &mut [u64], points: &[points::Record],
    arithmetic: &mut GridArithmetic<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<()> {
    let base = source.point_count()?;
    let mut sub_first = 0usize;
    for i in 0..layout.edges.count {
        observe(cancel)?;
        let raw = source.edge(i)?;
        let ids = match raw.ends { Ends::Existing(ids) => ids, Ends::New(_) => [base + 2*i, base + 2*i + 1] };
        let [a, b] = ids.map(|id| points[id].grid);
        let same_exact = if a == b {
            layout.points.row(words, ids[0])[2] == layout.points.row(words, ids[1])[2]
        } else { false };
        let mut flags = u64::from(a == b && !same_exact);
        let [x, y, radius, kind] = if let Some(arc) = raw.arc {
            let center @ [x, y] = points::quantize(grid, arc.center, arithmetic)?;
            let radius = arithmetic.round(arc.radius, 0, grid.pitch_nm())?;
            let circle_compatible = radius > 0 && on_circle(a, center, radius) && on_circle(b, center, radius);
            flags |= 2*u64::from(same_exact) + 4*u64::from(circle_compatible);
            let kind = if matches!(arc.direction, ArcDirection::Counterclockwise) { 1 } else { 2 };
            [x as u64, y as u64, radius as u64, kind]
        } else { [0; 4] };
        let (walk, next) = raw.walk.map_or((ABSENT, ABSENT), |(walk, next)| (walk as u64, next as u64));
        let (left, right) = raw.side.map_or((ABSENT, ABSENT), |side| (side.left as u64, side.right as u64));
        let count = if let GridGeometry::WireSet(wire) = source {
            wire.edge(i).ok_or_else(inconsistent)?.subinterval_count()
        } else { 0 };
        *layout.edges.row(words, i) = [ids[0] as u64, ids[1] as u64, x, y, radius, kind, flags,
            walk, next, left, right, sub_first as u64, count as u64];
        sub_first += count;
    }
    Ok(())
}

/// @brief 检查量化边端是否满足所声明格圆的整数方程。
/// 符号差转为无符号宽度。两个平方和超出 u128 时已严格大于任意可表示半径平方。
fn on_circle([x, y]: [i64; 2], [h, k]: [i64; 2], radius: i64) -> bool {
    let [dx, dy] = [x.abs_diff(h), y.abs_diff(k)].map(u128::from);
    let radius = radius as u128;
    (dx * dx).checked_add(dy * dy) == Some(radius * radius)
}
