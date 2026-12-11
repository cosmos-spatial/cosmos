use super::{AlgebraicCoordinate, AlgebraicPoint};
use cosmos_intersection::ArcDirection;

/// 已检代数边界上的解析圆弧。从起点沿指定方向首次抵达相异终点。
#[derive(Clone, Copy)]
pub struct AlgebraicArc {
    center: AlgebraicPoint,
    radius: AlgebraicCoordinate,
    endpoints: [AlgebraicPoint; 2],
    direction: ArcDirection,
}

impl AlgebraicArc {
    pub(super) fn new(
        center: AlgebraicPoint, radius: AlgebraicCoordinate, endpoints: [AlgebraicPoint; 2],
        direction: ArcDirection,
    ) -> Self {
        Self { center, radius, endpoints, direction }
    }

    /// 读取精确圆心，各坐标单位为纳米。
    pub fn center(self) -> AlgebraicPoint { self.center }
    /// 读取严格为正的精确圆半径，单位为纳米。
    pub fn radius(self) -> AlgebraicCoordinate { self.radius }
    /// 读取解析圆弧的精确起点和终点。
    pub fn endpoints(self) -> [AlgebraicPoint; 2] { self.endpoints }
    /// 读取从起点到终点的圆弧方向。
    pub fn direction(self) -> ArcDirection { self.direction }
}
