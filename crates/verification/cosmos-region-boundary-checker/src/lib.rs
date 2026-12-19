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
mod arc_profile;
mod clearance_bounds;
mod closed_boxes;
mod closed_counts;
mod segment_profile;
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
pub use algebraic::{AlgebraicOperands, boolean_algebraic_regions, intersect_ordinary_algebraic};
pub use algebraic::{PublishedRegionRef, RegionRelation, relate_published_regions};
pub use algebraic::{RegionSeedSelection, published_region_at_points};
pub use algebraic::{PublishedRegionConnectivity, RegionPieceComponents, RegionSelection, published_region_connectivity};
pub use algebraic::{DiskBoundaryHit, RegionDiskTrace};
pub use algebraic::{RegionRoundSegmentPlacements, RoundSegmentPlacement};
pub use algebraic::{RegionRoundSegmentTrace, RoundSegmentBoundaryHit};
pub use algebraic::{DiskBoundaryGap, RegionDiskGaps};
pub use algebraic::{BoundaryGap, RegionRoundSegmentGaps};
pub use algebraic::{RegionRoundSupportClearances, RoundSupportBoundaryClearance};
pub use algebraic::{DiskPlacement, RegionDiskPlacements, RegionComponentLocation, RegionComponentLocations};
pub use algebraic::{PublishedRegionLocationReport, published_region_location_report};
pub use algebraic::{PublishedRoundBoundaryReport, published_round_boundary_report};
pub use algebraic::{clip_wire_algebraic, intersect_wire_algebraic_ordinary};
pub use algebraic::{intersect_published_boundaries, intersect_wire_published_boundary};
pub use algebraic::{RegionCoverage, evaluate_published_mixed_chain, published_region_coverage};
pub use algebraic::{
    PublishedMixedChainTrace, RegionChainSide, RegionChainSource, RegionChainSpan, RegionChainWrite,
    trace_published_mixed_chain,
};
pub use algebraic::{PublishedRegionCoverageTrace, RegionCoverageSource, RegionCoverageSpan, trace_published_region_coverage};

pub use algebraic::{PublishedWirePartition, WireBoundaryMatch, WireRegionSpan, partition_wire_by_region};
pub use algebraic::{PublishedWireComponentPartition, WireComponentSpan, partition_wire_components};
pub use algebraic::{PublishedWireSourcePartition, WireSourceSpan, trace_wire_sources};
pub use algebraic::{PublishedWireSourceOrder, WireSourceVisit, WireVisitBoundary};
pub use algebraic::{PublishedWireVisitReport, published_wire_visits};
pub use algebraic::{buffer_published_wire, publish_round_union};
pub use algebraic::{boolean_round_batches, intersect_round_batches_ordinary};
pub use algebraic::{PublishedRoundIntersectionTrace, RoundIntersectionCurve, RoundIntersectionPoint, trace_round_batches_intersection};
pub use algebraic::{PublishedRoundUnionTrace, RoundBoundarySpan, trace_published_round_union};
pub use algebraic::{PublishedRoundBooleanTrace, RoundBooleanSpan, RoundBoundarySources, trace_round_batches_boolean};
pub use algebraic::buffer_published_points;
pub use algebraic::{GridArithmetic, GridScalar};
pub use algebraic::scene;
pub use algebraic::{AlgebraicDistanceSource, AlgebraicMetricDistanceNm, AlgebraicMetricExpression,
    AlgebraicMetricScalar, PublishedAlgebraicNearestPoints, algebraic_distance_borrowed_bytes,
    nearest_algebraic_published_points};
pub use algebraic::{AlgebraicProjectedInterval, AlgebraicProjectionGap, AlgebraicProjectedScalar,
    AlgebraicProjectionFrameView, PublishedAlgebraicProjection, project_published_algebraic_region};
pub use algebraic::algebraic_projection_ops;
pub use algebraic_projection_ops::{ProjectionMinimum, ProjectionWidthKind};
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
    closest_projection_span, compare_projection_gap, intersect_projections, reframe_projection, unite_projections,
    LineProjectionCost, LineProjectionFrame, LineProjectionFrameView, ProjectedInterval, ProjectionGap,
    ProjectionPart, PublishedLineProjection, project_ordinary_parts, project_published_region, project_published_wire, project_wire_parts,
};
pub use publication::wire_runs::{PublishedWireSourceRuns, WireRunMembership};
pub use publication::measure::{
    MeasureCost, MeasureInterval, MeasureUnit, PublishedRegionMeasure, PublishedWireLength, WireLengthScope,
    measure_algebraic_curves, measure_algebraic_region, measure_algebraic_projection, measure_projection, measure_published_contacts, measure_published_region, measure_published_wire,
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
pub use arc_profile::{
    ArcClearanceKnot, ArcClearanceParameter, ArcClearanceProfile, ArcParameterParts,
    publish_arc_clearance_profile,
};
pub use segment_profile::{
    RoundSupportContact, RoundSupportContacts, publish_round_support_contacts,
    RoundSupportComponents, RoundSupportConnectivity, publish_round_support_components,
    publish_round_support_interior_components,
    RoundSupportClearance, RoundSupportClearances, publish_round_support_clearances,
    RouteClearanceProfile, RouteDomain, RouteKnot, RouteParameter, RoutePiece, RoutePosition,
    RouteFeasible, RouteInterval, RouteLocation,
    RouteNearest, RouteNearestInterval, RouteVisit,
    RouteFeasibleNearest, RouteOptimalInterval,
    RouteClearanceHit, RouteClearanceHits,
    RoutePadClearanceHits, RoutePadTarget,
    RouteRoundClearanceHits,
    RouteMarginProfile, RouteStates,
    publish_route_margin_profile,
    publish_route_clearance_hits,
    publish_route_pad_clearance_hits,
    publish_route_round_clearance_hits,
    publish_route_nearest_to,
    publish_route_clearance_profile,
    CircularNearestPositions, CircularSource, publish_circular_nearest_positions,
    CircularNearestSources, publish_circular_nearest_among,
    SegmentNearestPositions, publish_segment_nearest_positions,
    SegmentNearestSources, publish_segment_nearest_among,
    CircleTraversal, CircleClearanceMap, CircleFeasibleParameters, publish_circle_obstacle_map,
    ArcClearanceEvent, ArcClearanceMap, ArcFeasibleInterval, ArcFeasibleParameters,
    publish_arc_clearance_map, publish_arc_obstacle_map, publish_segment_obstacle_map,
    ClearanceCondition, ClearanceRule, ArcFeasibleNearest, CircleFeasibleNearest, FeasibleNearest, FeasibleSteps, FeasibleWindow, NearestSteps,
    SegmentInterval as FeasibleInterval, SegmentParameters as FeasibleParameters,
    ClearanceFeet, ClearanceFoot, ClearanceFootKind, NearestSupports,
    RoundClearanceHits, RoundClearanceTarget,
    NearestRoundSupports, RoundSupport,
    ClearanceLocation, ClearancePoint, ClearanceStates, clearance_foot_grid_indices, clearance_grid_indices,
    ClearanceChange, ClearanceCounts, SegmentEvent as ClearanceEvent, SegmentMap as ClearanceMap,
    ClearanceMapCost, ClearanceTarget,
    ClearanceObstacle, ClearanceSupport,
    ClearanceKnot, ClearanceParameter, ClearanceParameterParts, ClearanceProfile,
    publish_segment_clearance_map, publish_segment_clearance_profile,
};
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
