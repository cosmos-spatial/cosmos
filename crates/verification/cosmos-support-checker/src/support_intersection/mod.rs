mod boolean_operation;
mod control;
mod dimension;
mod input;
mod isolated;
mod query;
mod regular;

pub use dimension::SupportIntersectionDimension;
pub use isolated::{
    PreparedWireRegionIntersection, PublishedOrdinarySupportIntersection, PublishedSupportContacts,
    isolated_contacts_published_supports, ordinary_intersection_published_supports,
    prepare_wire_region_curves, prepare_wire_region_intersection, wire_region_output_control_bytes,
};
pub(crate) use isolated::{verify_copied_point, verify_copied_rational};
pub use query::{intersection_dimension_published_supports, intersection_dimension_published_supports_with_outer_control};
pub use regular::{boolean_published_supports_with_outer_control, intersect_published_supports, subtract_published_supports, symmetric_difference_published_supports, union_published_supports};

#[cfg(test)]
mod tests;
pub use boolean_operation::SupportBooleanOperation;
