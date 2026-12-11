use crate::{
    abi::{
        self, ARC_CCW, ARC_CW, GRID_CIRCLE_COMPATIBLE, GRID_COLLAPSED, GRID_FULL_CIRCLE,
        GRID_MERGED, SEGMENT,
    },
    status::{INTERNAL, Result},
};
use cosmos_api::{ArcDirection, GridCurve, GridExport, GridPointSource};

pub(crate) mod tables;

/// 保留原始点号。扩展对象的非点来源用缺省表示，完整三类来源可从新表读取。
pub(crate) fn point(grid: &GridExport, index: usize) -> Result<abi::GridPoint> {
    let point = grid.point(index).ok_or(INTERNAL)?;
    let source = match point.source {
        GridPointSource::Point(value) => value as u64,
        _ => u64::MAX,
    };
    Ok(abi::GridPoint {
        x: point.grid[0],
        y: point.grid[1],
        exact_point: point.exact_point as u64,
        source,
        flags: if point.merged { GRID_MERGED } else { 0 },
        reserved: 0,
    })
}

/// 保留源方向、端点、游走及分量关系。塌缩和格圆不相容显式写入标记。
pub(crate) fn edge(grid: &GridExport, index: usize) -> Result<abi::GridEdge> {
    let edge = grid.edge(index).ok_or(INTERNAL)?;
    let optional = |id: Option<usize>| id.map_or(u64::MAX, |v| v as u64);
    let mut row = abi::GridEdge {
        start: edge.endpoints[0] as u64,
        end: edge.endpoints[1] as u64,
        center_x: 0,
        center_y: 0,
        radius: 0,
        walk: optional(edge.walk),
        next: optional(edge.successor),
        left: optional(edge.region_side.map(|side| side.left)),
        right: optional(edge.region_side.map(|side| side.right)),
        kind: SEGMENT,
        flags: if edge.collapsed { GRID_COLLAPSED } else { 0 },
    };
    if let GridCurve::Arc {
        center,
        radius,
        direction,
        full_circle,
        circle_compatible,
    } = edge.curve
    {
        row.kind = match direction {
            ArcDirection::Counterclockwise => ARC_CCW,
            ArcDirection::Clockwise => ARC_CW,
        };
        [row.center_x, row.center_y] = center;
        row.radius = radius;
        if full_circle {
            row.flags |= GRID_FULL_CIRCLE;
        }
        if circle_compatible {
            row.flags |= GRID_CIRCLE_COMPATIBLE;
        }
    }
    Ok(row)
}
