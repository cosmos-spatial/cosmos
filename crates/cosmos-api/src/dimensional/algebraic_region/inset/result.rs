use crate::{AlgebraicClosedSegment, AlgebraicPoint, AlgebraicRegion};

/// 普通闭圆盘内缩的精确维度与自持结果。
#[non_exhaustive]
pub enum ConvexInset {
    /// 没有能包含给定闭圆盘的中心。
    Empty,
    /// 唯一中心。
    Point(AlgebraicPoint),
    /// 非零闭线段包含全部中心。
    Segment(AlgebraicClosedSegment),
    /// 具有开内部的全部中心。
    Area(AlgebraicRegion),
}
