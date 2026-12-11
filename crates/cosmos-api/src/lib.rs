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
    algebraic_distance, disk_contacts, line_projection, nearest_points, offset_distance,
    point_region_distance, region_measure, region_relation, round_segment_clearance, wire_relation,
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
pub use algebraic_region::{AlgebraicInset,ErosionCurves,ErosionPoints};
pub use boolean::{difference, intersect, symmetric_difference, unite};
pub use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, ErrorStage, Result};
pub use cosmos_intersection::ArcDirection;
pub use cosmos_intersection::FillRule;
pub use cosmos_intersection::{ContourClosure, SourceDirection};
pub use cosmos_numeric::{IntegerSign, QuadraticBranch};
pub use region_similarity::{RegionSimilarity, RegionSimilarityCost, SimilarityOrientation, SimilarityRational};
pub use region_measure::{MeasureCost, MeasureInterval, MeasureUnit, RegionMeasure, WireLength};
pub use line_projection::{LineProjection, LineProjectionCost, LineProjectionFrame, LineProjectionFrameView, ProjectedInterval, ProjectionRational};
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
pub use round_segment_clearance::{
    RoundSegment, RoundSegmentClearance, RoundSegmentClearanceCost, RoundSegmentClearanceKind, RoundSegmentClearances,
    compare_round_segment_clearance, round_segment_clearances, round_segment_clearances_with_cancel,
};
pub use region_parts::{RegionPart, RegionParts};
pub use region_batch::{
    RegionBooleanOperation, RegionInstruction, evaluate_region_chain, evaluate_region_chain_with_cancel,
    intersect_regions, intersect_regions_with_cancel, symmetric_difference_regions, symmetric_difference_regions_with_cancel,
    unite_regions, unite_regions_with_cancel,
};
pub use region_relation::{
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
pub use wire_relation::{contour_self_relation, contour_self_relation_with_cancel, cross_contour_relation, cross_contour_relation_with_cancel};
pub use wire_set::WireSet;
pub use wire_network::{WireNetwork, WireNetworkHalfEdge};
pub use polygon_minkowski::{polygon_minkowski_sum,polygon_minkowski_sum_with_cancel};
pub use triangulation::{constrained_delaunay, constrained_delaunay_with_cancel, delaunay, delaunay_with_cancel, CdtInput, MeshDimension, TriangleConstraint, TriangleNeighbor,
    Triangulation, TriangulationCost, TriangulationEdge, TriangulationTriangle};
