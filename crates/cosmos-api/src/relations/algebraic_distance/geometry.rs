use crate::{
    AlgebraicClosedSegment, AlgebraicContactCurves, AlgebraicInset, AlgebraicIsolatedPoints,
    AlgebraicOrdinaryIntersection, AlgebraicPoint, AlgebraicRegion, AlgebraicScalarView,
    AlgebraicWireIntersection, ContactCurves, ConvexInset, DistanceGeometry, IsolatedPoints,
    OrdinaryIntersection, PointSet, WireIntersection, WireIsolatedPoints,
};
use cosmos_region_boundary_checker::AlgebraicDistanceSource;

/// 参加代数净距量测的闭几何。两侧操作数可各自选择任一变体。
#[derive(Clone, Copy)]
#[non_exhaustive]
pub enum AlgebraicDistanceGeometry<'a> {
    /// 整纳米点、普通精确点、线段/解析圆弧支撑或闭材料。
    Ordinary(DistanceGeometry<'a>),
    /// 普通区域与普通区域的完整集合交。
    OrdinaryRegionIntersection(&'a OrdinaryIntersection),
    /// 普通线线交或普通线面交的全部曲段和孤点。
    OrdinaryWireIntersection(&'a WireIntersection),
    /// 普通区域交的接触曲段。
    OrdinaryCurves(&'a ContactCurves),
    /// 普通区域交的孤点。
    OrdinaryRegionPoints(&'a IsolatedPoints),
    /// 普通线线交或线面交的孤点。
    OrdinaryWirePoints(&'a WireIsolatedPoints),
    /// 去重后的整纳米点集，集合的每一点都参与量测。
    PointSet(&'a PointSet),
    /// 普通或代数区域的全部真实边界，包含孔壁和岛边，不含材料内部。
    Boundary(crate::RegionRef<'a>),
    /// 任意已发布代数闭材料。
    Region(&'a AlgebraicRegion),
    /// 一份闭内缩的二维材料、余曲线及孤点的并。
    Inset(&'a AlgebraicInset),
    /// 两区域的完整普通交，包括面积、接触曲段和孤点。
    OrdinaryIntersection(&'a AlgebraicOrdinaryIntersection),
    /// 线网与代数区域的完整普通交，包括交曲段和孤点。
    WireIntersection(&'a AlgebraicWireIntersection),
    /// 一组独立的已发布闭曲段。即使首尾相接也不含围成的面积。
    Curves(&'a AlgebraicContactCurves),
    /// 独立的已发布孤点表。
    IsolatedPoints(&'a AlgebraicIsolatedPoints),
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
            Self::Boundary(v) => Source::Boundary(v.published()),
            Self::Ordinary(v) => Source::Ordinary(v.source()),
            Self::OrdinaryRegionIntersection(v) => Source::OrdinaryRegionIntersection(
                &v.area().0, v.contact_curves(), v.isolated_points(),
            ),
            Self::OrdinaryWireIntersection(v) =>
                Source::OrdinaryWireIntersection(&v.curves().0, v.isolated_points()),
            Self::OrdinaryCurves(v) => Source::OrdinaryCurves(v),
            Self::OrdinaryRegionPoints(v) => Source::OrdinaryRegionPoints(v),
            Self::OrdinaryWirePoints(v) => Source::OrdinaryWirePoints(v),
            Self::PointSet(v) => Source::PointSet(v),
            Self::Region(v) => Source::Region(&v.0),
            Self::OrdinaryIntersection(v) => Source::OrdinaryIntersection(
                &v.area().0, &v.contact_curves().0, &v.isolated_points().0,
            ),
            Self::WireIntersection(v) => Source::WireIntersection(&v.curves().0, &v.isolated_points().0),
            Self::Curves(v) => Source::Curves(&v.0),
            Self::IsolatedPoints(v) => Source::IsolatedPoints(&v.0),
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
