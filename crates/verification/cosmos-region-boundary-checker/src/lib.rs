#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! 从已检真面独立核验实际编号区域边界，并将完整规范几何封存为自持结果。

mod algebraic;
mod arrangement;
mod blocks;
mod capacity;
mod components;
mod disk_contacts;
mod error;
mod points;
mod publication;
mod point_location;
mod region_boolean;
mod round_segment_clearance;
mod run;
mod source;
mod walks;

pub use algebraic::{
    AlgebraicArcView,AlgebraicBoundaryPieceView,AlgebraicRationalView,AlgebraicScalarPart,AlgebraicScalarView,
    AlgebraicSegmentView,offset_published_region,offset_published_region_with_outer_control,
    AlgebraicArc, AlgebraicBoundaryPiece, AlgebraicClosedSegment, AlgebraicCoordinate, AlgebraicPoint,
    AlgebraicSegment, DiskOffsetAdmission, DiskOffsetCandidate, PublishedAlgebraicRegion,
    PublishedConvexInset, publish_convex_inset,
};
pub use algebraic::{AlgebraicOperands,boolean_algebraic_regions};
pub use algebraic::buffer_published_wire;
pub use algebraic::buffer_published_points;
pub use algebraic::{GridArithmetic, GridScalar};
pub use algebraic::{AlgebraicDistanceSource, AlgebraicMetricDistanceNm, AlgebraicMetricExpression,
    AlgebraicMetricScalar, PublishedAlgebraicNearestPoints, algebraic_distance_borrowed_bytes,
    nearest_algebraic_published_points};
pub use algebraic::{DistanceNm, DistanceSource, PublishedNearestPoints, nearest_published_points, ordinary_distance_borrowed_bytes};
pub use algebraic::{OffsetDistanceNm, OffsetDistanceOperands, OffsetNearestCoordinate, OffsetSquaredDistance,
    PublishedOffsetNearestPoints, nearest_offset_published_points, nearest_offset_with_resident_control};
pub use algebraic::{PublishedErosion,PublishedErosionCurves,PublishedErosionPoints,erode_published_region};
pub use capacity::{RegionBoundaryCheckCapacity, RegionBoundaryCheckStorage, region_boundary_check_capacity};
pub use cosmos_intersection::MaterialBooleanOperation;
pub use disk_contacts::{Disk, DiskContact, DiskContactCost, DiskContacts, publish_disk_contacts};
pub use publication::publish_disk_union;
pub use publication::similarity::{RegionSimilarity, RegionSimilarityCost, SimilarityOrientation, transform_published_region};
pub use publication::line_projection::{
    LineProjectionCost, LineProjectionFrame, LineProjectionFrameView, ProjectedInterval,
    PublishedLineProjection, project_published_region, project_published_wire,
};
pub use publication::measure::{
    MeasureCost, MeasureInterval, MeasureUnit, PublishedRegionMeasure, PublishedWireLength,
    measure_published_region, measure_published_wire,
};
pub use point_location::{RegionPointLocation, RegionPointLocationCost, RegionPointLocations,
    locate_filled_contours_batch, locate_region, locate_region_batch};
pub use publication::point_distance::{
    IndexedPointRegionDistances, NearestArc, NearestMaterial, PointRegionDistance, PointRegionDistanceCost, PointRegionDistances,
    distance_to_published_boundary, distance_to_published_region,
};
pub use publication::{
    PublishedOrdinaryIntersection, PublishedRegionPart, PublishedRegionParts,
    PublishedContactCurve, PublishedContactCurves, PublishedIsolatedContacts, PublishedRegion, PublishedRegionComponent, PublishedRegionEdge, PublishedRegionGeometry,
    PublishedRegionWalk, RegionCoordinate, RegionPoint, RegionRational,
    publish_region, region_publication_allocation_bytes,
};
pub use run::{CheckedRegionBoundaryNumbering, verify_region_boundary_numbering};
pub use region_boolean::{
    DirectedFragment, publish_integer_contours,
    boolean_published_regions, boundary_support_published_region, contact_curves_published_regions, difference_published_segments, intersect_published_segments, intersection_dimension_published_regions,
    isolated_contacts_published_regions, publish_raw_directed_region, union_published_segments,
    boolean_published_regions_with_outer_control, publish_raw_directed_region_with_outer_control,
    intersection_dimension_published_regions_with_outer_control, intersection_dimension_published_regions_with_resident_control,
    ordinary_intersection_published_regions_with_outer_control,
    boundary_support_published_region_with_outer_control, clip_published_wire, intersect_published_wire_region_ordinary,
    boolean_many_published_regions, boolean_many_published_regions_with_covered,
    evaluate_published_region_chain, evaluate_published_region_chain_with_covered,
    PublishedWireNetwork, WireNetworkHalfEdge, build_published_wire_network, split_published_region,
    polygon_minkowski_sum,
};
pub use round_segment_clearance::{
    RoundSegmentClearance, RoundSegmentClearanceCost, RoundSegmentClearanceKind, RoundSegmentClearances,
    publish_round_segment_clearances,
};

#[cfg(test)]
extern crate self as cosmos_region_boundary_checker;
#[cfg(test)]
#[path = "../tests/support/mod.rs"]
mod test_modules;
#[cfg(test)]
use test_modules::*;
#[cfg(test)]
#[path = "../tests/support/wide_candidates.rs"]
mod fragment_candidates_support;
