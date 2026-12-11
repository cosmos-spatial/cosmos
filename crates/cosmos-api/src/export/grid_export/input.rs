use super::{capacity, inconsistent};
use crate::{AlgebraicClosedSegment, AlgebraicPoint, AlgebraicRegion, ContactCurves, ErosionCurves,
    ErosionPoints, IsolatedPoints, Point, PointSet, Region, Result, WireIsolatedPoints, WireSet};
use cosmos_region_boundary_checker::GridScalar;
use core::mem::size_of;

/// 平台网格导出的精确输入。多维结果可借出任一维的已发布对象分别导出。
#[non_exhaustive]
#[derive(Clone, Copy)]
pub enum GridGeometry<'a> {
    Point(Point),
    PointSet(&'a PointSet),
    WireSet(&'a WireSet),
    Region(&'a Region),
    AlgebraicRegion(&'a AlgebraicRegion),
    ContactCurves(&'a ContactCurves),
    IsolatedPoints(&'a IsolatedPoints),
    WireIsolatedPoints(&'a WireIsolatedPoints),
    ErosionCurves(&'a ErosionCurves),
    ErosionPoints(&'a ErosionPoints),
    AlgebraicPoint(AlgebraicPoint),
    AlgebraicSegment(AlgebraicClosedSegment),
}

pub(crate) type ExactPoint<'a> = [GridScalar<'a>; 2];

impl<'a> GridGeometry<'a> {
    pub(super) fn borrowed_bytes(self) -> Result<u64> {
        match self {
            Self::Point(_) | Self::AlgebraicPoint(_) | Self::AlgebraicSegment(_) => Ok(0),
            Self::PointSet(set) => set.borrowed_bytes(),
            Self::WireSet(wire) => wire.0.borrowed_bytes(),
            Self::Region(region) => region.0.borrowed_bytes(),
            Self::AlgebraicRegion(region) => region.0.borrowed_bytes(),
            Self::ContactCurves(curves) => curves.borrowed_bytes(),
            Self::IsolatedPoints(points) => points.borrowed_bytes(),
            Self::WireIsolatedPoints(points) => points.borrowed_bytes(),
            Self::ErosionCurves(curves) => curves.0.borrowed_bytes(),
            Self::ErosionPoints(points) => points.0.borrowed_bytes(),
        }
    }

    pub(crate) fn point_count(self) -> Result<usize> {
        Ok(match self {
            Self::Point(_) | Self::AlgebraicPoint(_) => 1,
            Self::PointSet(set) => usize::try_from(set.len()).map_err(|_| capacity())?,
            Self::WireSet(wire) => wire.point_count(),
            Self::Region(region) => region.point_count(),
            Self::IsolatedPoints(points) => points.point_count(),
            Self::WireIsolatedPoints(points) => points.point_count(),
            Self::ErosionPoints(points) => points.len(),
            _ => 0,
        })
    }

    pub(crate) fn point(self, i: usize) -> Result<ExactPoint<'a>> {
        Ok(match self {
            Self::Point(point) => integer_point(point),
            Self::PointSet(set) => integer_point(set.get(i as u64)?),
            Self::WireSet(wire) => wire.point(i).ok_or_else(inconsistent)?.0
                .map(|v| GridScalar::Quadratic(v.into())),
            Self::Region(region) => region.point(i).ok_or_else(inconsistent)?.0
                .map(|v| GridScalar::Quadratic(v.into())),
            Self::IsolatedPoints(points) => points.point(i).ok_or_else(inconsistent)?.0
                .map(|v| GridScalar::Quadratic(v.into())),
            Self::WireIsolatedPoints(points) => points.point(i).ok_or_else(inconsistent)?.0
                .map(|v| GridScalar::Quadratic(v.into())),
            Self::ErosionPoints(points) => points.point(i).ok_or_else(inconsistent)?.map(GridScalar::General),
            Self::AlgebraicPoint(point) => point.coordinates().map(GridScalar::Compact),
            _ => return Err(inconsistent()),
        })
    }

    pub(crate) fn edge_count(self) -> usize {
        match self {
            Self::WireSet(set) => set.edge_count(),
            Self::Region(region) => region.edge_count(),
            Self::AlgebraicRegion(region) => region.boundary_piece_count(),
            Self::ContactCurves(curves) => curves.curve_count(),
            Self::ErosionCurves(curves) => curves.len(),
            Self::AlgebraicSegment(_) => 1,
            _ => 0,
        }
    }

    pub(super) fn frame_bytes() -> u64 { size_of::<[Self; 8]>() as u64 }
}

fn integer_point(point: Point) -> ExactPoint<'static> {
    [point.x(), point.y()].map(|axis| GridScalar::Integer(i64::from(axis)))
}
