//! 自持网格的完整拓扑、来源及几何表。编号与当前网格对象绑定。
use crate::{status::{INTERNAL, Result}, views::ABSENT};
use cosmos_api::{ContourClosure, GridExport, GridPointSource, RegionComponentKind, SourceDirection};

#[repr(C)]
pub(crate) struct Info {
    pub counts: [u64; 8],
    pub origin_nm: [i64; 2],
    pub pitch_nm: u32,
    pub flags: u32,
}

#[repr(C)]
pub(crate) struct Row {
    pub values: [u64; 13],
}

pub(crate) fn counts(grid: &GridExport) -> [usize; 8] {
    [
        grid.point_count(), grid.edge_count(), grid.walk_count(), grid.component_count(),
        grid.component_member_count(), grid.wire_source_count(), grid.wire_subinterval_count(),
        grid.wire_claim_count(),
    ]
}

pub(crate) fn info(grid: &GridExport) -> Info {
    Info {
        counts: counts(grid).map(|count| count as u64),
        origin_nm: grid.grid().origin_nm(),
        pitch_nm: grid.grid().pitch_nm(),
        flags: u32::from(grid.has_region_components()),
    }
}

pub(crate) fn read(grid: &GridExport, table: usize, index: usize) -> Result<Row> {
    let optional = |id: Option<usize>| id.map_or(ABSENT, |value| value as u64);
    let mut row = [ABSENT; 13];
    match table {
        0 => {
            let point = grid.point(index).ok_or(INTERNAL)?;
            let [kind, a, b, c] = match point.source {
                GridPointSource::Point(id) => [0, id as u64, ABSENT, ABSENT],
                GridPointSource::EdgeEndpoint { edge, end } => [1, edge as u64, end as u64, ABSENT],
                GridPointSource::WireSubintervalEndpoint { edge, subinterval, end } => {
                    [2, edge as u64, subinterval as u64, end as u64]
                }
            };
            row[..8].copy_from_slice(&[point.grid[0] as u64, point.grid[1] as u64, point.exact_point as u64,
                u64::from(point.merged), kind, a, b, c]);
        }
        1 => {
            let edge = super::edge(grid, index)?;
            let subintervals = grid.edge(index).ok_or(INTERNAL)?.wire_subintervals;
            let first = if subintervals.is_empty() { ABSENT } else { subintervals.start as u64 };
            row = [
                edge.start, edge.end, edge.center_x as u64, edge.center_y as u64, edge.radius as u64,
                u64::from(edge.kind), u64::from(edge.flags), edge.walk, edge.next, edge.left, edge.right,
                first, subintervals.len() as u64,
            ];
        }
        2 => {
            let walk = grid.walk(index).ok_or(INTERNAL)?;
            row[..3].copy_from_slice(&[walk.first_edge as u64, walk.edge_count as u64, optional(walk.left_component)]);
        }
        3 => {
            let component = grid.component(index).ok_or(INTERNAL)?;
            let kind = match component.kind {
                RegionComponentKind::Exterior => 0,
                RegionComponentKind::Interior => 1,
                RegionComponentKind::Hole => 2,
            };
            row[..3].copy_from_slice(&[kind, component.members.start as u64, component.members.len() as u64]);
        }
        4 => row[0] = grid.component_member(index).ok_or(INTERNAL)? as u64,
        5 => {
            let source = grid.wire_source(index).ok_or(INTERNAL)?;
            let closed = u64::from(matches!(source.closure, ContourClosure::Closed));
            row[..5].copy_from_slice(&[source.contour as u64, source.fragment as u64, closed,
                optional(source.previous), optional(source.next)]);
        }
        6 => {
            let sub = grid.wire_subinterval(index).ok_or(INTERNAL)?;
            row[..6].copy_from_slice(&[sub.edge as u64, sub.subinterval as u64, sub.endpoints[0] as u64,
                sub.endpoints[1] as u64, sub.claims.start as u64, sub.claims.len() as u64]);
        }
        7 => {
            let (source, direction) = grid.wire_claim(index).ok_or(INTERNAL)?;
            row[..2].copy_from_slice(&[source as u64, u64::from(matches!(direction, SourceDirection::Reverse))]);
        }
        _ => return Err(INTERNAL),
    }
    Ok(Row { values: row })
}
