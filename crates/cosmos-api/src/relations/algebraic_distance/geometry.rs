use crate::{AlgebraicClosedSegment, AlgebraicInset, AlgebraicPoint, AlgebraicRegion, AlgebraicScalarView,
    ConvexInset, DistanceGeometry};
use cosmos_region_boundary_checker::AlgebraicDistanceSource;

/// 参加代数净距量测的闭几何。两侧操作数可各自选择任一变体。
#[derive(Clone, Copy)]
#[non_exhaustive]
pub enum AlgebraicDistanceGeometry<'a> {
    /// 整纳米点、普通精确点、线段/解析圆弧支撑或闭材料。
    Ordinary(DistanceGeometry<'a>),
    /// 任意已发布代数闭材料。
    Region(&'a AlgebraicRegion),
    /// 一份闭内缩的二维材料、余曲线及孤点的并。
    Inset(&'a AlgebraicInset),
    /// 凸闭内缩，包含空、点、线段和面积结果。
    ConvexInset(&'a ConvexInset),
    /// 自持紧凑代数点。
    Point(AlgebraicPoint),
    /// 已发布代数点的精确横纵坐标视图。
    PointView([AlgebraicScalarView<'a>; 2]),
    /// 自持紧凑代数线段。
    Segment(AlgebraicClosedSegment),
}

impl<'a> From<DistanceGeometry<'a>> for AlgebraicDistanceGeometry<'a> {
    fn from(value: DistanceGeometry<'a>) -> Self { Self::Ordinary(value) }
}

impl<'a> AlgebraicDistanceGeometry<'a> {
    pub(crate) fn source(self) -> AlgebraicDistanceSource<'a> {
        use AlgebraicDistanceSource as Source;
        match self {
            Self::Ordinary(v) => Source::Ordinary(v.source()),
            Self::Region(v) => Source::Region(&v.0),
            Self::Inset(v) => Source::Inset(&v.area.0, &v.curves.0, &v.points.0),
            Self::ConvexInset(ConvexInset::Area(v)) => Source::Region(&v.0),
            Self::ConvexInset(ConvexInset::Point(v)) => Source::Point(*v),
            Self::Point(v) => Source::Point(v),
            Self::ConvexInset(ConvexInset::Segment(v)) => Source::Segment(*v),
            Self::Segment(v) => Source::Segment(v),
            Self::ConvexInset(ConvexInset::Empty) => Source::Empty,
            Self::PointView(v) => Source::PointView(v),
        }
    }
}
