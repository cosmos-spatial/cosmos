//! 几何所有者的类型唯一决定借用入口。分项和整份均保持原寿命，不另造发布对象。
use super::AlgebraicDistanceGeometry;
use crate::{
    AlgebraicContactCurves, AlgebraicIsolatedPoints, AlgebraicOrdinaryIntersection, AlgebraicRegion,
    AlgebraicWireIntersection, ContactCurves, DistanceGeometry, IsolatedPoints, OrdinaryIntersection,
    PointSet, Region, WireIntersection, WireIsolatedPoints, WireSet,
};

impl<'a> From<&'a OrdinaryIntersection> for AlgebraicDistanceGeometry<'a> {
    fn from(v: &'a OrdinaryIntersection) -> Self { Self::OrdinaryRegionIntersection(v) }
}

impl<'a> From<&'a WireIntersection> for AlgebraicDistanceGeometry<'a> {
    fn from(v: &'a WireIntersection) -> Self { Self::OrdinaryWireIntersection(v) }
}

impl<'a> From<&'a ContactCurves> for AlgebraicDistanceGeometry<'a> {
    fn from(v: &'a ContactCurves) -> Self { Self::OrdinaryCurves(v) }
}

impl<'a> From<&'a IsolatedPoints> for AlgebraicDistanceGeometry<'a> {
    fn from(v: &'a IsolatedPoints) -> Self { Self::OrdinaryRegionPoints(v) }
}

impl<'a> From<&'a WireIsolatedPoints> for AlgebraicDistanceGeometry<'a> {
    fn from(v: &'a WireIsolatedPoints) -> Self { Self::OrdinaryWirePoints(v) }
}

impl<'a> From<&'a PointSet> for AlgebraicDistanceGeometry<'a> {
    fn from(v: &'a PointSet) -> Self { Self::PointSet(v) }
}

impl<'a> From<&'a AlgebraicOrdinaryIntersection> for AlgebraicDistanceGeometry<'a> {
    fn from(v: &'a AlgebraicOrdinaryIntersection) -> Self { Self::OrdinaryIntersection(v) }
}

impl<'a> From<&'a AlgebraicWireIntersection> for AlgebraicDistanceGeometry<'a> {
    fn from(v: &'a AlgebraicWireIntersection) -> Self { Self::WireIntersection(v) }
}

impl<'a> From<&'a AlgebraicContactCurves> for AlgebraicDistanceGeometry<'a> {
    fn from(v: &'a AlgebraicContactCurves) -> Self { Self::Curves(v) }
}

impl<'a> From<&'a AlgebraicIsolatedPoints> for AlgebraicDistanceGeometry<'a> {
    fn from(v: &'a AlgebraicIsolatedPoints) -> Self { Self::IsolatedPoints(v) }
}

impl<'a> From<&'a AlgebraicRegion> for AlgebraicDistanceGeometry<'a> {
    fn from(v: &'a AlgebraicRegion) -> Self { Self::Region(v) }
}

impl<'a> From<&'a WireSet> for AlgebraicDistanceGeometry<'a> {
    fn from(v: &'a WireSet) -> Self { Self::Ordinary(DistanceGeometry::Wire(v)) }
}

impl<'a> From<&'a Region> for AlgebraicDistanceGeometry<'a> {
    fn from(v: &'a Region) -> Self { Self::Ordinary(DistanceGeometry::Region(v)) }
}
