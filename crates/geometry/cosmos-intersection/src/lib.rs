#![no_std]
#![forbid(unsafe_code)]

//! 库内精确载体与闭片段求交；不签发公共几何身份或预算准入。

pub mod algebraic_pair;
mod arc_direction;
mod arc_division;
pub use arc_division::{ArcMidpoint, ArcDomainLayout, ArcDomainPlan, ArcDomainWorkspace, ArcRatioDomain,
    arc_axis_coefficient_count, arc_domain_layout, arc_domain_layout_for_source, arc_domain_probe_words,
    decide_arc_ratio_domain, derive_arc_axis_cover, arc_midpoint,
    verify_arc_axis_cover, verify_arc_midpoint, verify_arc_ratio_point};
mod arrangement_components;
mod arrangement_faces;
mod arrangement_rotation;
mod candidate_kind;
mod canonical_support;
mod check_primitives;
mod qualified_source;
mod fragment_point_location;
mod qualified_overlap;
mod checked_input;
mod capacity;
mod circle_axis_widths;
mod circle_overlap;
mod circle_pair;
mod construction;
mod coordinate;
mod endpoint_check;
mod event_merge;
mod fragment_candidates;
mod fragment_interval;
mod fragment_reborrow;
mod horizontal_extrema;
mod horizontal_location;
mod interior_point;
mod point_components;
mod point_orientation;
pub use point_components::{PointComponents, decompose_point};
pub use point_orientation::orientation_three_points;
mod similarity;
mod carrier_values;
mod carrier_construction;
mod carrier_construction_result;
mod point_formula;
mod point_interpolation_result;
mod point_interpolation;
pub use point_interpolation::interpolate_point_pair;
pub use carrier_construction::{line_through_two_points, verify_two_point_line_denial,
    circle_from_center_point, verify_center_point_circle_denial,
    circle_through_three_points, verify_circle_contradiction};
pub use carrier_values::{ExactCircle, ExactLine};
pub use carrier_construction_result::{CenterPointCircle, TwoPointLine, ThreePointCircle, CircleContradiction};
pub use point_interpolation_result::PointInterpolation;
pub use similarity::{CircleImage, LineImage, RationalSimilarity};
mod line_projection;
pub use line_projection::{linear_image, linear_image_check, stationary_on_arc};
mod point_distance;
pub use point_distance::{squared_point_distance, squared_point_distance_check};
mod input;
mod line_circle;
mod line_overlap;
mod line_pair;
mod overlap_capacity;
mod overlap_component;
mod overlap_input;
mod overlap_preflight;
mod overlap_result;
mod pair_capacity;
mod pair_component;
mod pair_construction;
mod pair_input;
mod pair_query;
mod pair_result;
mod rational_steps;
mod result;
mod segment_arc;
mod segment_capacity;
mod segment_input;
mod segment_order;
mod segment_workspace;
mod selection;
mod storage;

pub use arc_direction::ArcDirection;
pub use arrangement_components::{
    ArrangementAnchorSlot, ArrangementComponent, ArrangementComponents, ArrangementComponentsCapacity,
    ArrangementComponentsStorage, ArrangementSubedgeSlot, RefinedHalfEdgeView,
};
pub use arrangement_faces::{
    ArrangementWindingStorage, FillRule,
    ArrangementFaceCapacity, ArrangementFaceStorage, ArrangementFaces, ArrangementMaterial,
    ArrangementMaterialCapacity, ArrangementMaterialStorage, FaceBoundaryCycles, FaceProbeEvidence,
    FaceProbeHit, FaceProbeSlot, MaterialBooleanOperation, MaterialDualNode, MaterialMember, MaterialProgram, MaterialStep,
    ProbeEdgeSlot, ProbeHeightSlot, walk_material_dual,
};
pub use arrangement_rotation::{
    ArrangementRotation, ArrangementRotationCapacity, ArrangementRotationPlan, ArrangementRotationStorage,
    BoundaryCycle, HalfEdgeView,
};
pub use capacity::{LineCircleCapacity, line_circle_capacity};
pub use canonical_support::{
    CanonicalCarrier, CanonicalEdgeSlot, CanonicalEdgeView, CanonicalPointSlot, CanonicalSubinterval,
    CanonicalSubintervals, CanonicalSupport, CanonicalSupportCapacity, CanonicalSupportStorage,
    SupportCoverageCutSlot, SupportPieceSlot,
};
pub use circle_overlap::same_circle_arcs_overlap;
pub use circle_pair::{CircleCrossingCapacity, ordered_circle_crossings};
pub use circle_axis_widths::CircleAxisWidths;
pub use check_primitives::SupportPredicates;
pub use qualified_source::{QualifiedContours, QualifiedFragment};
pub use fragment_point_location::FragmentPointLocation;
pub use qualified_overlap::qualified_same_carrier_overlap;
pub use checked_input::{QuadraticInputLimbs, RationalInputLimbs, check_quadratic_input, check_rational_input};
pub use coordinate::ExactCoordinate;
pub use event_merge::{
    ContourClosure, ContourInput, EdgeCoverageSlot, EdgeSources, EventCandidatePair, EventCutSlot,
    EventEdge, EventEdgeView, EventMerge, EventMergeCapacity, EventMergeStorage, EventPointSlot,
    EventSource, EventSourceView, PointCoverageSlot, PointPosition, PointSources, SourceDirection,
    event_merge_capacity, merge_fragment_events,
};
pub use fragment_candidates::{
    BoundEventMergePlan, CompleteEventMerge, FragmentBoundsSlot, FragmentBoundsSources, FragmentCandidateCapacity,
    FragmentCandidateWorkspace, PreparedFragmentCandidates,
    FragmentCandidates, count_fragment_candidates, fragment_candidate_capacity,
    generate_fragment_candidates, prepare_fragment_candidates, visit_cross_fragment_candidates, visit_cross_qualified_candidates,
};
pub use fragment_reborrow::{FragmentInputLimbs, ReborrowedFragment, ReborrowedFragmentView};
pub use horizontal_location::{HorizontalPoint, HorizontalWorkspace, HorizontalWorkspaceCapacity, MonotoneBranch, split_horizontal};
pub use fragment_candidates::{visit_ranked_closed_boxes, visit_ranked_cross_closed_boxes};
pub use pair_component::RefinedPointView;
pub use event_merge::sort::try_sort;
pub use input::LineCircleInput;
pub use interior_point::{InteriorPointCapacity, interior_point_capacity, strict_fragment_interior_point};
pub use line_circle::line_circle_candidates;
pub use line_overlap::same_line_segments_overlap;
pub use overlap_capacity::{SameCarrierOverlapCapacity, same_carrier_overlap_capacity};
pub use overlap_component::OverlapComponent;
pub use overlap_input::{
    RationalCircleInput, RationalLineInput, SameCircleArcsInput, SameLineSegmentsInput,
};
pub use overlap_result::{OverlapArc, OverlapComponents, OverlapSegment};
pub use pair_capacity::{
    FragmentPairCapacity, FragmentPairWidths, axis_probe_pair_layouts, fragment_pair_capacity, fragment_pair_recheck_layouts,
};
pub use pair_component::{
    FragmentIntersectionComponent, FragmentIntersectionPoint, FragmentIntersectionStorage,
};
pub use pair_input::PrimitiveFragment;
pub use pair_query::{fragment_pair_intersection, fragments_intersect, qualified_fragment_pair_intersection};
pub use pair_result::FragmentIntersection;
pub use result::{CandidatePoints, ExactPoint};
pub use segment_arc::segment_arc_intersections;
pub use segment_capacity::{SegmentArcCapacity, segment_arc_capacity};
pub use segment_input::{PointInput, SegmentArcInput};
