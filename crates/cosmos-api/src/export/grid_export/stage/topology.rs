use super::{ABSENT, CancellationToken, GridGeometry, Layout, Result, inconsistent, observe};
use crate::{ContourClosure, Region, RegionComponentKind, SourceDirection, WireSet};
use core::mem::size_of;

pub(super) fn control_bytes() -> u64 {
    size_of::<([crate::RegionWalk<'_>; 4], [crate::RegionComponent<'_>; 4], [crate::WireSource; 4],
        [crate::WireSubinterval<'_>; 4], [usize; 40])>() as u64
}

pub(super) fn write(source: GridGeometry<'_>, layout: Layout, words: &mut [u64], cancel: CancellationToken<'_>) -> Result<()> {
    match source {
        GridGeometry::Region(region) => region_directory(region, layout, words, cancel),
        GridGeometry::AlgebraicRegion(region) => {
            for edge in 0..layout.edges.count {
                observe(cancel)?;
                let (walk, _) = region.boundary_piece_topology(edge).ok_or_else(inconsistent)?;
                let row = layout.walks.row(words, walk);
                if row[1] == 0 { *row = [edge as u64, 0, ABSENT]; }
                row[1] += 1;
            }
            Ok(())
        }
        GridGeometry::WireSet(wire) => wire_directory(wire, layout, words, cancel),
        _ => Ok(()),
    }
}

fn region_directory(region: &Region, layout: Layout, words: &mut [u64], cancel: CancellationToken<'_>) -> Result<()> {
    for walk in 0..layout.walks.count {
        observe(cancel)?;
        let row = region.walk(walk).ok_or_else(inconsistent)?;
        let start = row.edge(0).ok_or_else(inconsistent)?;
        *layout.walks.row(words, walk) = [start as u64, row.edge_count() as u64, row.left_component as u64];
    }
    let mut first = 0usize;
    for component in 0..layout.components.count {
        observe(cancel)?;
        let row = region.component(component).ok_or_else(inconsistent)?;
        let kind = match row.kind { RegionComponentKind::Interior => 0, RegionComponentKind::Exterior => 1, RegionComponentKind::Hole => 2 };
        *layout.components.row(words, component) = [kind, first as u64, row.member_count() as u64];
        for member in row.members() {
            observe(cancel)?;
            *layout.members.row(words, first) = [member as u64];
            first += 1;
        }
    }
    Ok(())
}

fn wire_directory(wire: &WireSet, layout: Layout, words: &mut [u64], cancel: CancellationToken<'_>) -> Result<()> {
    let optional = |value: Option<usize>| value.map_or(ABSENT, |i| i as u64);
    for source in 0..layout.sources.count {
        observe(cancel)?;
        let src = wire.source(source).ok_or_else(inconsistent)?;
        *layout.sources.row(words, source) = [src.contour as u64, src.fragment as u64,
            u64::from(matches!(src.closure, ContourClosure::Closed)), optional(src.previous), optional(src.next)];
    }
    let mut row = 0;
    let mut claim = 0;
    for edge in 0..layout.edges.count {
        observe(cancel)?;
        let count = wire.edge(edge).ok_or_else(inconsistent)?.subinterval_count();
        for sub in 0..count {
            observe(cancel)?;
            let piece = wire.subinterval(edge, sub).ok_or_else(inconsistent)?;
            let a = wire.point_count() + 2 * row;
            *layout.subintervals.row(words, row) = [edge as u64, sub as u64, a as u64, (a+1) as u64,
                claim as u64, piece.sources().len() as u64];
            for (source, direction) in piece.sources() {
                observe(cancel)?;
                *layout.claims.row(words, claim) = [source as u64, u64::from(matches!(direction, SourceDirection::Reverse))];
                claim += 1;
            }
            row += 1;
        }
    }
    Ok(())
}
