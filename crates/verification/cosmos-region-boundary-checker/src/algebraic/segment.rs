use super::{AlgebraicCoordinate, AlgebraicPoint};

/// 已检代数边界上的非零有向线段，载线方程为 `n[0]*x + n[1]*y = offset`。
#[derive(Clone, Copy)]
pub struct AlgebraicSegment {
    normal: [AlgebraicCoordinate; 2],
    offset: AlgebraicCoordinate,
    endpoints: [AlgebraicPoint; 2],
}

impl AlgebraicSegment {
    pub(super) fn new(
        normal: [AlgebraicCoordinate; 2], offset: AlgebraicCoordinate, endpoints: [AlgebraicPoint; 2],
    ) -> Self {
        Self { normal, offset, endpoints }
    }

    /// 读取载线方程的两个法向分量。圆盘外扩使用以纳米度量的原边位移法向。
    pub fn normal(self) -> [AlgebraicCoordinate; 2] { self.normal }
    /// 读取载线方程的右端。圆盘外扩中其量纲为平方纳米。
    pub fn offset(self) -> AlgebraicCoordinate { self.offset }
    /// 读取线段的精确起点和终点。
    pub fn endpoints(self) -> [AlgebraicPoint; 2] { self.endpoints }
}
