use super::{with_control};
use crate::{CancellationToken, AlgebraicInset, AlgebraicRegion, ErosionCurves, ErosionPoints, OrdinaryIntersection,
    Region, Result, WireIntersection, WireSet};
use cosmos_region_boundary_checker::{PublishedErosion, erode_published_region, intersect_published_wire_region_ordinary};
use cosmos_support_checker::{PublishedOrdinarySupportIntersection, ordinary_intersection_published_supports};
use core::mem::size_of;

pub fn intersect_all(a: &Region, b: &Region, outer: u64, cancel: CancellationToken<'_>) -> Result<OrdinaryIntersection> {
    crate::ordinary_intersection::intersect_ordinary_with_outer_control(a, b, cancel, outer)
}

pub fn intersect_wires_all(a: &WireSet, b: &WireSet, outer: u64, cancel: CancellationToken<'_>) -> Result<WireIntersection> {
    let outer = super::with_state_covered(outer, cancel)?;
    let bytes = size_of::<([&WireSet; 4], [Result<WireIntersection>; 2], [PublishedOrdinarySupportIntersection; 2])>();
    ordinary_intersection_published_supports(&a.0, &b.0, cancel, with_control(outer, bytes)?)
        .map(WireIntersection::from_published)
}

pub fn intersect_wire_region_all(wire: &WireSet, region: &Region, outer: u64, cancel: CancellationToken<'_>) -> Result<WireIntersection> {
    let bytes = size_of::<([&WireSet; 2], [&Region; 2], [Result<WireIntersection>; 2], [PublishedOrdinarySupportIntersection; 2])>();
    intersect_published_wire_region_ordinary(&wire.0, &region.0, cancel, with_control(outer, bytes)?)
        .map(WireIntersection::from_published)
}

pub fn inset_all(region: &Region, radius: u32, outer: u64, cancel: CancellationToken<'_>) -> Result<AlgebraicInset> {
    let outer = super::with_state_covered(outer, cancel)?;
    let bytes = size_of::<([&Region; 3], [PublishedErosion; 2], [Result<AlgebraicInset>; 3], [u64; 4])>();
    let PublishedErosion { area, curves, points } =
        erode_published_region(&region.0, radius, false, cancel, with_control(outer, bytes)?)?;
    Ok(AlgebraicInset { area: AlgebraicRegion(area), curves: ErosionCurves(curves), points: ErosionPoints(points) })
}

pub fn erosion_curve_ranges(curves: &ErosionCurves) -> Result<[[usize; 2]; 2]> {
    curves.0.borrowed_allocation_ranges()
}

pub fn erosion_point_ranges(points: &ErosionPoints) -> Result<[[usize; 2]; 2]> {
    points.0.borrowed_allocation_ranges()
}
