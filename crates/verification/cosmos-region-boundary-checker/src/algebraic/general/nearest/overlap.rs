use super::DistanceSource::{self, Point, Region, Wire};
use crate::{PublishedOrdinaryIntersection, RegionPointLocation, error::{capacity_error, rejected},
    intersect_published_wire_region_ordinary, locate_region, ordinary_intersection_published_regions_with_outer_control};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{QuadraticInputLimbs, RationalInputLimbs};
use cosmos_numeric::IntegerSign;
use cosmos_support_checker::PublishedOrdinarySupportIntersection;

pub(super) enum Overlap<'a> {
    None,
    Integer([i32; 2], [[u32; 1]; 2]),
    Direct([QuadraticInputLimbs<'a>; 2]),
    Wire(PublishedOrdinarySupportIntersection),
    Area(PublishedOrdinaryIntersection),
}

impl Overlap<'_> {
    pub(super) fn borrowed_bytes(&self) -> Result<u64> {
        match self {
            Self::Wire((curves, points)) => curves.borrowed_bytes()?.checked_add(points.borrowed_bytes()?).ok_or_else(capacity_error),
            Self::Area((area, curves, points)) => {
                let points = points.borrowed_bytes()?;
                area.borrowed_bytes()?.checked_add(curves.borrowed_bytes()?)
                    .and_then(|n| n.checked_add(points)).ok_or_else(capacity_error)
            }
            _ => Ok(0),
        }
    }

    pub(super) fn point(&self) -> Result<Option<[QuadraticInputLimbs<'_>; 2]>> {
        Ok(match self {
            Self::None => None,
            Self::Direct(p) => Some(*p),
            Self::Integer(point, magnitude) => Some(core::array::from_fn(|i| {
                let (sign, numerator) = match point[i].signum() {
                    -1 => (IntegerSign::Negative, &magnitude[i][..]),
                    0 => (IntegerSign::Zero, &[][..]),
                    _ => (IntegerSign::Positive, &magnitude[i][..]),
                };
                QuadraticInputLimbs { center: RationalInputLimbs { sign, numerator, denominator: &[1] }, radical: None }
            })),
            Self::Wire((curves, _)) if curves.edge_count() != 0 => {
                Some(curves.point(0).ok_or_else(rejected)?.0.map(Into::into))
            }
            Self::Wire((_, points)) if points.point_count() != 0 => {
                Some(points.point(0).ok_or_else(rejected)?.0.map(Into::into))
            }
            Self::Area((area, _, _)) if area.edge_count() != 0 => {
                Some(area.point(0).ok_or_else(rejected)?.0.map(Into::into))
            }
            Self::Area((_, curves, _)) if curves.curve_count() != 0 => {
                Some(curves.curve(0).ok_or_else(rejected)?.endpoints[0].0.map(Into::into))
            }
            Self::Area((_, _, points)) if points.point_count() != 0 => {
                Some(points.point(0).ok_or_else(rejected)?.0.map(Into::into))
            }
            _ => None,
        })
    }
}

/// @brief 为含材料的一侧找实际公共点。边界交为空时也须覆盖完全包含。
/// @note 复用已独立核验的三态定位及普通交。只取真实闭交上的一个点。
pub(super) fn find<'a>([a, b]: [DistanceSource<'a>; 2], outer: u64, cancel: CancellationToken<'_>) -> Result<Overlap<'a>> {
    match (a, b) {
        (Point(p), Region(r)) | (Region(r), Point(p)) => {
            if locate_region(r, p, cancel, outer)? != RegionPointLocation::Exterior {
                let point = [p.x(), p.y()];
                Ok(Overlap::Integer(point, point.map(|c| [c.unsigned_abs()])))
            } else { Ok(Overlap::None) }
        }
        (Region(a), Region(b)) if a.shares_geometry(b) => Ok(Overlap::Direct(a.edge_input(0, cancel)?.endpoints[0])),
        (Wire(a), Wire(b)) if core::ptr::eq(a, b) => Ok(Overlap::Direct(a.edge_input(0, cancel)?.endpoints[0])),
        (Region(left), Region(right)) => {
            if super::spatial::strictly_separated([a, b], cancel)? { return Ok(Overlap::None); }
            ordinary_intersection_published_regions_with_outer_control(left, right, cancel, outer).map(Overlap::Area)
        }
        (Wire(w), Region(r)) | (Region(r), Wire(w)) => {
            if super::spatial::strictly_separated([a, b], cancel)? { return Ok(Overlap::None); }
            intersect_published_wire_region_ordinary(w, r, cancel, outer).map(Overlap::Wire)
        }
        _ => Ok(Overlap::None),
    }
}
