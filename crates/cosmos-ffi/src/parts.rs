//! 自持分维报告及其可独立移交的原生所有者。
use crate::object::Object;
use cosmos_api::{
    AlgebraicInset, AlgebraicOrdinaryIntersection, AlgebraicWireIntersection, GridGeometry, OrdinaryIntersection, WireIntersection,
};

pub(crate) enum Parts {
    RegionIntersection(OrdinaryIntersection),
    AlgebraicIntersection(AlgebraicOrdinaryIntersection),
    WireIntersection(WireIntersection),
    AlgebraicWireIntersection(AlgebraicWireIntersection),
    Inset(AlgebraicInset),
}

impl Parts {
    /// 固定按二维、一维、零维排列。存在但为空的分维对象仍有自己的所有者。
    pub(crate) fn sources(&self) -> [Option<GridGeometry<'_>>; 3] {
        use GridGeometry as G;
        match self {
            Self::RegionIntersection(value) => [
                Some(G::Region(value.area())), Some(G::ContactCurves(value.contact_curves())),
                Some(G::IsolatedPoints(value.isolated_points())),
            ],
            Self::AlgebraicIntersection(value) => [
                Some(G::AlgebraicRegion(value.area())), Some(G::ErosionCurves(value.contact_curves())),
                Some(G::ErosionPoints(value.isolated_points())),
            ],
            Self::AlgebraicWireIntersection(value) => [
                None, Some(G::ErosionCurves(value.curves())), Some(G::ErosionPoints(value.isolated_points())),
            ],
            Self::WireIntersection(value) => [
                None, Some(G::WireSet(value.curves())), Some(G::WireIsolatedPoints(value.isolated_points())),
            ],
            Self::Inset(value) => [
                Some(G::AlgebraicRegion(&value.area)), Some(G::ErosionCurves(&value.curves)),
                Some(G::ErosionPoints(&value.points)),
            ],
        }
    }

    pub(crate) fn into_objects(self) -> [Option<Object>; 3] {
        match self {
            Self::RegionIntersection(value) => {
                let (area, curves, points) = value.into_parts();
                [Some(Object::Region(area)), Some(Object::ContactCurves(curves)), Some(Object::IsolatedPoints(points))]
            }
            Self::AlgebraicIntersection(value) => {
                let (area, curves, points) = value.into_parts();
                [Some(Object::AlgebraicRegion(area)), Some(Object::ErosionCurves(curves)), Some(Object::ErosionPoints(points))]
            }
            Self::AlgebraicWireIntersection(value) => {
                let (curves, points) = value.into_parts();
                [None, Some(Object::ErosionCurves(curves)), Some(Object::ErosionPoints(points))]
            }
            Self::WireIntersection(value) => {
                let (curves, points) = value.into_parts();
                [None, Some(Object::Wire(curves)), Some(Object::WireIsolatedPoints(points))]
            }
            Self::Inset(value) => [
                Some(Object::AlgebraicRegion(value.area)), Some(Object::ErosionCurves(value.curves)),
                Some(Object::ErosionPoints(value.points)),
            ],
        }
    }
}
