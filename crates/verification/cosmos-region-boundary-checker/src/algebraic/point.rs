use super::AlgebraicCoordinate;

/// 同一平面坐标系下的精确点。每轴坐标单位为纳米。
#[derive(Clone, Copy, Debug)]
pub struct AlgebraicPoint([AlgebraicCoordinate; 2]);

impl AlgebraicPoint {
    pub(super) fn new(x: AlgebraicCoordinate, y: AlgebraicCoordinate) -> Self { Self([x, y]) }

    /// 按 x、y 次序读取两轴精确坐标。
    pub fn coordinates(self) -> [AlgebraicCoordinate; 2] { self.0 }
}
