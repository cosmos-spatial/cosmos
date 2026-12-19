#![no_std]
#![forbid(unsafe_code)]

//! 面向应用的二维正则区域、代数区域、整纳米点集与精确结果查询。

mod dimensional;
use dimensional::{algebraic_region, rectangle, region, region_parts, wire_set};
mod operations;
use operations::{
    boolean, ordinary_intersection, point_buffer, polygon_minkowski, region_batch,
    region_similarity, triangulation, wire_intersection, wire_network,
};
mod relations;
use relations::{
    arc_profile,
    algebraic_distance, disk_contacts, line_projection, nearest_points, offset_distance,
    point_region_distance, region_measure, region_relation, round_segment_clearance, segment_profile,
    wire_relation,
};
mod export;
use export::{exact_export, grid_export};

#[doc(hidden)]
pub mod bridge;

pub use algebraic_region::{
    AlgebraicArcView,AlgebraicBoundaryPieceView,AlgebraicRationalView,AlgebraicScalarPart,AlgebraicScalarView,
    AlgebraicSegmentView,
    AlgebraicArc, AlgebraicBoundaryPiece, AlgebraicClosedSegment, AlgebraicCoordinate, AlgebraicPoint,
    AlgebraicPointLocation, AlgebraicRegion, AlgebraicSegment, ConvexInset,
};
pub use algebraic_region::AlgebraicOperands;
pub use algebraic_region::{AlgebraicContactCurves, AlgebraicIsolatedPoints, AlgebraicOrdinaryIntersection};
pub use operations::round_trace::{RoundBoundarySpan, RoundUnionTrace, trace_round_union, trace_round_union_with_cancel};
pub use operations::round_origins::{RoundIntersectionTrace, RoundIntersectionCurve, RoundIntersectionPoint,
    trace_round_intersection, trace_round_intersection_with_cancel};
pub use operations::round_boolean_trace::{RoundBooleanTrace, RoundBooleanSpan, RoundBoundarySources,
    trace_round_boolean, trace_round_boolean_with_cancel};
pub use operations::round_union::{
    boolean_round_supports, boolean_round_supports_with_cancel,
    intersect_round_supports_ordinary, intersect_round_supports_ordinary_with_cancel,
    union_round_supports, union_round_supports_with_cancel,
};
pub use algebraic_region::{AlgebraicInset,ErosionCurves,ErosionPoints};
pub use boolean::{difference, intersect, symmetric_difference, unite};
pub use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, ErrorStage, Result};
pub use cosmos_intersection::ArcDirection;
pub use cosmos_intersection::FillRule;
pub use cosmos_intersection::{ContourClosure, SourceDirection};
pub use cosmos_numeric::{IntegerSign, QuadraticBranch};
pub use region_similarity::{RegionSimilarity, RegionSimilarityCost, SimilarityOrientation, SimilarityRational};
pub use region_measure::{MeasureCost, MeasureInterval, MeasureUnit, RegionMeasure, WireLength};
pub use line_projection::{LineProjection, LineProjectionCost, LineProjectionFrame, LineProjectionFrameView, ProjectedInterval, ProjectionGap, ProjectionRational};
pub use line_projection::{ProjectionMinimum, ProjectionWidthKind};
pub use line_projection::{AlgebraicProjection, AlgebraicProjectedInterval, AlgebraicProjectedScalar,
    AlgebraicProjectionFrameView, AlgebraicProjectionGap};
pub use cosmos_pointset::{
    Point, PointSet, PointSetIndex, RawPoint32, RawPoint64,
    create_point_set_i32, create_point_set_i32_with_cancellation, create_point_set_i64,
    create_point_set_i64_with_cancellation, difference_point_sets,
    difference_point_sets_with_cancellation, intersect_point_sets,
    intersect_point_sets_with_cancellation, symmetric_difference_point_sets,
    symmetric_difference_point_sets_with_cancellation, unite_point_sets,
    unite_point_sets_with_cancellation,
};
pub use cosmos_region_boundary::{RegionComponentKind, RegionIntersectionDimension};
pub use disk_contacts::{Disk, DiskContact, DiskContactCost, DiskContactKind, DiskContacts, disk_contacts, disk_contacts_with_cancel, union_disks, union_disks_with_cancel};
pub use exact_export::{ExactExportGeometry, with_exact_export};
pub use grid_export::{Grid, GridCurve, GridEdge, GridExport, GridGeometry, GridPoint,
    GridPointSource, GridRegionSide, GridWalk, GridComponent, GridWireSubinterval,
    export_grid, export_grid_with_cancel};
pub use cosmos_region_boundary_checker::{
    WireLengthScope, WireLengthScope as WireLocationScope, WireRunMembership,
    DirectedFragment,
    RegionPointLocation, RegionPointLocationCost, RegionPointLocations,
    PublishedContactCurve as ContactCurve, PublishedContactCurves as ContactCurves,
    PublishedIsolatedContacts as IsolatedPoints,
    PublishedRegionComponent as RegionComponent, PublishedRegionEdge as RegionEdge,
    PublishedRegionGeometry as RegionGeometry, PublishedRegionWalk as RegionWalk,
    RegionCoordinate, RegionPoint, RegionRational,
};
pub use ordinary_intersection::{OrdinaryIntersection, intersect_ordinary, intersect_ordinary_with_cancel};
pub use algebraic_distance::{AlgebraicDistanceGeometry, AlgebraicMetricDistanceNm, AlgebraicMetricExpression,
    AlgebraicMetricScalar, AlgebraicNearestPoints, nearest_algebraic_points,
    nearest_algebraic_points_with_cancel};
pub use nearest_points::{DistanceGeometry, DistanceNm, NearestPoints, nearest_points, nearest_points_with_cancel};
pub use offset_distance::{OffsetDistanceNm, OffsetDistanceOperands, OffsetNearestCoordinate, OffsetNearestPoints,
    OffsetSquaredDistance, nearest_offset_points, nearest_offset_points_with_cancel};
pub use point_buffer::{buffer_points,buffer_points_with_cancel,buffer_points_by_diameter,buffer_points_by_diameter_with_cancel};
pub use point_region_distance::{NearestArc, NearestMaterial, PointRegionDistance, PointRegionDistanceCost,
    PointRegionDistanceResult, PointRegionDistances};
pub use region::Region;
pub use arc_profile::{
    CircularNearestPositions, CircularSource, arc_nearest_positions, arc_nearest_positions_with_cancel,
    circle_nearest_positions, circle_nearest_positions_with_cancel,
    CircularNearestSources, arc_nearest_among, arc_nearest_among_with_cancel,
    circle_nearest_among, circle_nearest_among_with_cancel,
    CircleTraversal, CircleClearanceMap, CircleFeasibleParameters,
    circle_obstacle_map, circle_obstacle_map_with_cancel,
    ArcClearanceEvent, ArcClearanceMap, ArcFeasibleInterval, ArcFeasibleParameters,
    arc_clearance_map, arc_clearance_map_with_cancel, arc_obstacle_map, arc_obstacle_map_with_cancel,
    ArcClearanceKnot, ArcClearanceParameter, ArcClearanceProfile, ArcParameterParts,
    arc_clearance_profile, arc_clearance_profile_with_cancel,
};
pub use relations::route_profile::{
    RouteClearanceProfile, RouteDomain, RouteKnot, RouteParameter, RoutePiece, RoutePosition,
    RouteFeasible, RouteInterval, RouteLocation,
    RouteNearest, RouteNearestInterval, RouteVisit,
    RouteFeasibleNearest, RouteOptimalInterval,
    RouteClearanceHit, RouteClearanceHits,
    RoutePadClearanceHits, RoutePadTarget,
    RouteRoundClearanceHits,
    RouteMarginProfile, RouteStates,
    route_margin_profile, route_margin_profile_with_cancel,
    route_clearance_hits, route_clearance_hits_with_cancel,
    route_pad_clearance_hits, route_pad_clearance_hits_with_cancel,
    route_round_clearance_hits, route_round_clearance_hits_with_cancel,
    route_nearest_to, route_nearest_to_with_cancel,
    route_clearance_profile, route_clearance_profile_with_cancel,
};
pub use segment_profile::{
    SegmentNearestPositions, segment_nearest_positions, segment_nearest_positions_with_cancel,
    SegmentNearestSources, segment_nearest_among, segment_nearest_among_with_cancel,
    ClearanceCondition, ClearanceRule, ArcFeasibleNearest, CircleFeasibleNearest, FeasibleNearest, FeasibleSteps, FeasibleWindow, NearestSteps, FeasibleInterval, FeasibleParameters,
    ClearanceFeet, ClearanceFoot, ClearanceFootKind, NearestSupports,
    RoundClearanceHits, RoundClearanceTarget,
    NearestRoundSupports, RoundSupport,
    ClearanceLocation, ClearancePoint, ClearanceStates,
    ClearanceChange, ClearanceCounts, ClearanceEvent, ClearanceMap, ClearanceMapCost, ClearanceTarget,
    ClearanceObstacle, ClearanceSupport,
    ClearanceKnot, ClearanceParameter, ClearanceParameterParts, ClearanceProfile,
    segment_clearance_map, segment_clearance_map_with_cancel,
    segment_obstacle_map, segment_obstacle_map_with_cancel,
    segment_clearance_profile, segment_clearance_profile_with_cancel,
};
pub use relations::round_support_contacts::{
    RoundSupportContact, RoundSupportContacts, round_support_contacts, round_support_contacts_with_cancel,
};
pub use relations::round_support_components::{
    RoundSupportComponents, RoundSupportConnectivity, round_support_components, round_support_components_with_cancel,
    round_support_interior_components, round_support_interior_components_with_cancel,
};
pub use relations::round_support_clearance::{
    RoundSupportClearance, RoundSupportClearances, round_support_clearances, round_support_clearances_with_cancel,
};
pub use round_segment_clearance::{
    RoundSegment, RoundSegmentClearance, RoundSegmentClearanceCost, RoundSegmentClearanceKind, RoundSegmentClearances,
    compare_round_segment_clearance, round_segment_clearances, round_segment_clearances_with_cancel,
};
pub use region_parts::{RegionPart, RegionParts};
pub use operations::mixed_chain_trace::{
    MixedRegionChainTrace, RegionChainSide, RegionChainSource, RegionChainSpan, RegionChainWrite,
    trace_mixed_region_chain, trace_mixed_region_chain_with_cancel,
};
pub use operations::region_coverage_trace::{
    RegionCoverageSource, RegionCoverageSpan, RegionCoverageTrace, trace_region_coverage,
    trace_region_coverage_with_cancel,
};
pub use region_batch::{
    RegionCoverage, region_coverage, region_coverage_with_cancel,
    RegionBooleanOperation, RegionInstruction, evaluate_region_chain, evaluate_region_chain_with_cancel,
    MixedRegionInstruction, evaluate_mixed_region_chain, evaluate_mixed_region_chain_with_cancel,
    intersect_regions, intersect_regions_with_cancel, symmetric_difference_regions, symmetric_difference_regions_with_cancel,
    unite_regions, unite_regions_with_cancel,
};
pub use relations::scene::{
    SceneObject, ScenePair, SceneReport, SceneRequirement, SceneRule, query_scene, query_scene_with_cancel,
};
pub use region_relation::{
    WireRegionPartition, WireRegionSpan, WireBoundaryMatch,
    DiskBoundaryHit, RegionDiskTrace,
    RegionRoundSegmentPlacements, RoundSegmentPlacement,
    RegionRoundSegmentTrace, RoundSegmentBoundaryHit,
    DiskBoundaryGap, RegionDiskGaps,
    BoundaryGap, RegionRoundSegmentGaps,
    RegionRoundSupportPlacements, RoundSupportPlacement,
    RegionRoundSupportTrace, RoundSupportBoundaryHit, RegionRoundSupportGaps,
    RegionRoundSupportClearances, RoundSupportBoundaryClearance,
    RoundBoundaryReport, trace_round_boundary, trace_round_boundary_with_cancel,
    DiskPlacement, RegionDiskPlacements, RegionComponentLocation, RegionComponentLocations, WireComponentPartition, WireComponentSpan,
    WireSourcePartition, WireSourceSpan, WireSourceOrder, WireSourceVisit, WireVisitBoundary,
    WireSourceJunction, WireSourceTransition, WireSourceRuns, WireSourceRun,
    WireVisitReport, WireVisitRuns, trace_wire_visits, trace_wire_visits_with_cancel,
    RegionSeedSelection, select_region_at_points, select_region_at_points_with_cancel,
    RegionConnectivity, RegionPieceComponents, RegionSelection, region_connectivity, region_connectivity_with_cancel,
    RegionLocationReport, locate_region_components, locate_region_components_with_cancel,
    RegionRef, RegionRelation, relate_regions, relate_regions_with_cancel,
    intersection_dimension, intersection_dimension_with_cancel, intersects, intersects_with_cancel,
    touches, touches_with_cancel,
};
pub use cosmos_support_checker::{
    ContourPassage, ContourPassageKind, ContourRelationConclusion, ContourRelationConclusionKind,
    ContourRelationKind, ContourRelationReport, ContourSelfRelationConclusion, ContourSelfRelationConclusionKind,
    DirectedContour, OriginalFragmentPosition, PublishedSource as WireSource, PublishedSupportContacts as WireIsolatedPoints,
    SupportCarrier as WireCarrier, SupportCoordinate as WireCoordinate, SupportEdge as WireEdge,
    SupportIntersectionDimension as WireIntersectionDimension, SupportPoint as WirePoint,
    SupportRational as WireRational, SupportSubinterval as WireSubinterval,
};
pub use wire_intersection::WireIntersection;
pub use operations::wire_algebraic::{
    AlgebraicWireIntersection, intersect_region_boundaries, intersect_region_boundaries_with_cancel,
};
pub use wire_relation::{contour_self_relation, contour_self_relation_with_cancel, cross_contour_relation, cross_contour_relation_with_cancel};
pub use wire_set::WireSet;
pub use wire_network::{WireNetwork, WireNetworkHalfEdge};
pub use polygon_minkowski::{polygon_minkowski_sum,polygon_minkowski_sum_with_cancel};
pub use triangulation::{constrained_delaunay, constrained_delaunay_with_cancel, delaunay, delaunay_with_cancel, CdtInput, MeshDimension, TriangleConstraint, TriangleNeighbor,
    Triangulation, TriangulationCost, TriangulationEdge, TriangulationTriangle};
