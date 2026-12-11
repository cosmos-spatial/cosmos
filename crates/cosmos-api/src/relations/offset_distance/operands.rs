use crate::{AlgebraicRegion, DistanceGeometry};

/// 按实际左、右位置传入普通闭几何和直接发布的闭圆盘外扩。
#[derive(Clone, Copy)]
pub enum OffsetDistanceOperands<'a> {
    OffsetLeft(&'a AlgebraicRegion, DistanceGeometry<'a>),
    OffsetRight(DistanceGeometry<'a>, &'a AlgebraicRegion),
    Both(&'a AlgebraicRegion, &'a AlgebraicRegion),
}
