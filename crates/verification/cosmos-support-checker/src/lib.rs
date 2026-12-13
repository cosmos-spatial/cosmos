#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

//! 从原轮廓验证 DR-6 规范支撑及完整来源，发布自持的精确只读结果。

mod check;
mod complete_events;
mod contour_relation;
mod embedding;
mod pair_scan;
mod published_input;
pub use published_input::{ProjectionEdge, PublishedGeometryProjection, projection_control_bytes, with_projected_fragments};
mod encode;
mod error;
mod exact;
mod integer_contour;
mod payload;
mod publish;
mod raw_publish;
mod result;
mod region;
mod support_intersection;

pub use payload::{SupportEdge, SupportSubinterval};
pub use complete_events::{
    check_complete_event_embedding, contour_event_geometry_control_bytes,
    contour_event_numeric_leaf_bytes, with_complete_contour_events,
};
pub use publish::{PreparedSupport, publish_canonical_support, support_publication_allocation_bytes};
pub use raw_publish::{
    contour_support_control_bytes, prepare_contour_support, publish_raw_support,
    publish_raw_support_with_outer_control,
};
pub use result::{PublishedSupport, PublishedSource};
pub use integer_contour::{
    DirectedContour, DirectedFragment, IntegerContours, integer_contour_control_bytes,
    measure_integer_contours, publish_integer_support, validate_directed_fragment, with_integer_contours,
};
pub use support_intersection::{
    PreparedWireRegionIntersection, prepare_wire_region_curves, prepare_wire_region_intersection,
    wire_region_output_control_bytes,
    PublishedOrdinarySupportIntersection, PublishedSupportContacts, SupportBooleanOperation, SupportIntersectionDimension,
    boolean_published_supports_with_outer_control, intersect_published_supports, intersection_dimension_published_supports,
    intersection_dimension_published_supports_with_outer_control, isolated_contacts_published_supports, ordinary_intersection_published_supports,
    subtract_published_supports, symmetric_difference_published_supports, union_published_supports,
};
pub use exact::{SupportCarrier, SupportCoordinate, SupportPoint, SupportRational};
pub use contour_relation::{
    ContourPassage, ContourPassageKind, ContourRelationCapacity, ContourRelationConclusion,
    ContourRelationConclusionKind, ContourRelationKind, ContourRelationReport,
    ContourRelationStorage, ContourSelfRelationConclusion, ContourSelfRelationConclusionKind,
    OriginalFragmentPosition, RawContourBatch, contour_relation_capacity, recognize_contour_relation,
    recognize_integer_cross_contour_relation, recognize_integer_self_relation,
    recognize_raw_contour_relation, recognize_raw_self_relation,
};
pub use embedding::{CheckedEventEmbedding, EventEmbeddingCapacity, EventEmbeddingStorage, event_embedding_capacity, verify_event_embedding};
pub use region::{
    CheckedArrangementRegion, RegionCheckCapacity, RegionCheckStorage, RegionOwnership,
    region_width_control_bytes,
    region_check_capacity, verify_arrangement_boolean, verify_arrangement_intersection,
    check_budgeted_arrangement_fill, check_budgeted_arrangement_input_pair, check_budgeted_arrangement_region,
    check_budgeted_arrangement_program, material_program_check_control_bytes,
    verify_arrangement_input_pair, verify_arrangement_region,
};

#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../geometry/cosmos-intersection/tests/canonical_support_fixture/mod.rs"]
mod canonical_support_fixture;
#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../geometry/cosmos-intersection/tests/event_merge_support/mod.rs"]
mod event_merge_support;
#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../geometry/cosmos-intersection/tests/fragment_candidates_support/mod.rs"]
mod fragment_candidates_support;
#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../geometry/cosmos-intersection/tests/arrangement_components_fixture/mod.rs"]
mod arrangement_components_fixture;
#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../geometry/cosmos-intersection/tests/arrangement_faces_fixture/mod.rs"]
mod arrangement_faces_fixture;
#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../geometry/cosmos-intersection/tests/arrangement_material_fixture/mod.rs"]
mod arrangement_material_fixture;
