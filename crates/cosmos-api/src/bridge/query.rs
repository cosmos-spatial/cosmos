//! 在原生精确入口中并入 C 调用仍活的借用和外层控制。
use super::{with_control};
use crate::{CancellationToken,
    AlgebraicRegion, ContourRelationReport, DirectedContour, FillRule, LineProjection,
    LineProjectionFrame, Point, PointRegionDistances, Region, RegionCoordinate, RegionInstruction,
    RegionIntersectionDimension, RegionMeasure, RegionPointLocation, RegionPointLocations,
    RegionSimilarity, Result, WireIntersectionDimension, WireLength, WireSet,
    bridge::{GridScalar, MaterialBooleanOperation},
};
use cosmos_region_boundary_checker as region;
use cosmos_support_checker as support;
use core::mem::size_of;
pub use cosmos_region_boundary_checker::IndexedPointRegionDistances;

const CONTROL: usize = size_of::<(
    [Result<Region>; 4], [Result<PointRegionDistances>; 4], [Result<RegionPointLocations>; 4],
    [Result<LineProjection>; 4], [Option<ContourRelationReport>; 4],
    [RegionSimilarity<'_>; 3], [LineProjectionFrame<'_>; 3], [usize; 48],
)>();

pub fn region_dimension(a: &Region, b: &Region, outer: u64, cancel: CancellationToken<'_>) -> Result<RegionIntersectionDimension> {
    region::intersection_dimension_published_regions_with_resident_control(&a.0, &b.0, cancel, with_control(outer, CONTROL)?)
}

pub fn wire_dimension(a: &WireSet, b: &WireSet, outer: u64, cancel: CancellationToken<'_>) -> Result<WireIntersectionDimension> {
    let outer = super::with_state_covered(outer, cancel)?;
    support::intersection_dimension_published_supports_with_outer_control(&a.0, &b.0, cancel, with_control(outer, CONTROL)?)
}

pub fn boundary(region: &Region, outer: u64, cancel: CancellationToken<'_>) -> Result<WireSet> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::boundary_support_published_region_with_outer_control(&region.0, cancel, with_control(outer, CONTROL)?).map(WireSet)
}

pub fn locate(region: &Region, point: Point, outer: u64, cancel: CancellationToken<'_>) -> Result<RegionPointLocation> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::locate_region(&region.0, point, cancel, with_control(outer, CONTROL)?)
}

pub fn locate_algebraic(region: &AlgebraicRegion, point: Point, outer: u64, cancel: CancellationToken<'_>) -> Result<RegionPointLocation> {
    let outer = if matches!(region.boundary_piece(0), Some(crate::AlgebraicBoundaryPiece::Expanded)) {
        super::with_state_covered(outer, cancel)?
    } else {
        outer
    };
    region.locate_with_outer_control(point, cancel, with_control(outer, CONTROL)?)
}

pub fn locate_batch(region: &Region, points: &[Point], outer: u64, cancel: CancellationToken<'_>) -> Result<RegionPointLocations> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::locate_region_batch(&region.0, points, cancel, with_control(outer, CONTROL)?)
}

pub fn locate_contours(
    contours: &[&[Point]], fill: FillRule, points: &[Point], outer: u64, cancel: CancellationToken<'_>,
) -> Result<RegionPointLocations> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::locate_filled_contours_batch(contours, fill, points, cancel, with_control(outer, CONTROL)?)
}

pub fn contour_relation(contours: &[DirectedContour<'_>], cross: bool, outer: u64, cancel: CancellationToken<'_>) -> Result<Option<ContourRelationReport>> {
    let outer = super::with_state_covered(outer, cancel)?;
    let control = with_control(outer, CONTROL)?;
    if cross {
        support::recognize_integer_cross_contour_relation(contours, cancel, control).map(|v| v.report())
    } else {
        support::recognize_integer_self_relation(contours, cancel, control).map(|v| v.report())
    }
}

pub fn nearest(region: &Region, points: &[Point], boundary: bool, outer: u64, cancel: CancellationToken<'_>) -> Result<PointRegionDistances> {
    let outer = super::with_state_covered(outer, cancel)?;
    let control = with_control(outer, CONTROL)?;
    if boundary {
        region::distance_to_published_boundary(&region.0, points, cancel, control)
    } else {
        region::distance_to_published_region(&region.0, points, cancel, control)
    }
}

pub fn index_nearest(value: PointRegionDistances, outer: u64, cancel: CancellationToken<'_>) -> Result<IndexedPointRegionDistances> {
    let outer = super::with_state_covered(outer, cancel)?;
    IndexedPointRegionDistances::new(value, cancel, with_control(outer, CONTROL)?)
}

pub fn boolean_many(
    inputs: &[&Region], operation: MaterialBooleanOperation, input_bytes: u64, outer: u64, covered: u64, cancel: CancellationToken<'_>,
) -> Result<Region> {
    region::boolean_many_published_regions_with_covered(
        inputs.iter().map(|region| &region.0), operation, cancel, input_bytes, with_control(outer, CONTROL)?, covered,
    ).map(Region)
}

pub fn region_chain(
    seed: &Region, inputs: &[RegionInstruction<'_>], input_bytes: u64, outer: u64, covered: u64, cancel: CancellationToken<'_>,
) -> Result<Region> {
    region::evaluate_published_region_chain_with_covered(
        &seed.0, inputs.iter().map(|step| (step.operation, &step.operand.0)),
        cancel, input_bytes, with_control(outer, CONTROL)?, covered,
    ).map(Region)
}

pub fn transform(region: &Region, transform: RegionSimilarity<'_>, outer: u64, cancel: CancellationToken<'_>) -> Result<Region> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::transform_published_region(&region.0, transform, cancel, with_control(outer, CONTROL)?).map(|(v, _)| Region(v))
}

pub fn project_region(region: &Region, frame: LineProjectionFrame<'_>, outer: u64, cancel: CancellationToken<'_>) -> Result<LineProjection> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::project_published_region(&region.0, frame, cancel, with_control(outer, CONTROL)?).map(|(v, _)| v)
}

pub fn project_wire(wire: &WireSet, frame: LineProjectionFrame<'_>, outer: u64, cancel: CancellationToken<'_>) -> Result<LineProjection> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::project_published_wire(&wire.0, frame, cancel, with_control(outer, CONTROL)?).map(|(v, _)| v)
}

pub fn measure_region(region: &Region, width_bits: u32, outer: u64, cancel: CancellationToken<'_>) -> Result<RegionMeasure> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::measure_published_region(&region.0, width_bits, cancel, with_control(outer, CONTROL)?).map(|(v, _)| v)
}

pub fn measure_wire(wire: &WireSet, width_bits: u32, outer: u64, cancel: CancellationToken<'_>) -> Result<WireLength> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::measure_published_wire(&wire.0, width_bits, cancel, with_control(outer, CONTROL)?).map(|(v, _)| v)
}

pub fn region_scalar(value: RegionCoordinate<'_>) -> GridScalar<'_> {
    GridScalar::Quadratic(value.into())
}
