use crate::algebraic::AlgebraicScalarView;

/// 精确平方距离，单位为平方纳米。
#[derive(Clone, Copy)]
pub enum OffsetSquaredDistance<'a> {
    Zero,
    /// `(√source_squared_distance − radius_nm)²`，括号中严格为正。
    Offset { source_squared_distance: AlgebraicScalarView<'a>, radius_nm: u64 },
}
