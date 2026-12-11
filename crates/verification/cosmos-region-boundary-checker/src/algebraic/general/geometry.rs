//! 由物理来源读出的载体与整数半径外扩所需的解析算子。

mod source;
mod support;
mod split;
pub(super) use support::Geometry;
pub(super) use source::source_point;

use super::numbers::Value;
use cosmos_intersection::ArcDirection;

pub(super) type Point = [Value; 2];

#[derive(Clone, Copy)]
pub(super) enum Carrier {
    /// ax+by=c。所有分量在同一零根或一源根域。
    Line([Value; 3]),
    /// 圆心为 xy，rho 为半径平方，radius 为由同源导出的正实半径。
    Circle { center: Point, rho: Value, radius: Value },
}

#[derive(Clone, Copy)]
pub(super) struct SourceEdge {
    pub(super) carrier: Carrier,
    pub(super) endpoints: [Point; 2],
    pub(super) arc: Option<ArcDirection>,
}

impl Carrier {
    pub(super) fn coefficients(self) -> [Value; 3] {
        match self {
            Self::Line(abc) => abc,
            Self::Circle { center: [h, k], rho, .. } => [h, k, rho],
        }
    }
}
