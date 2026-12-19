//! 将单输入已检编号迁移为自持 Region。冻结、实际读取核对和提交共享同一载荷所有权链。

mod contact_curves;
mod contact_curves_check;
mod contact_curves_publish;
pub(crate) mod convex_sum;
pub(crate) mod disk;
mod disk_union;
mod encode;
mod geometry;
mod isolated;
pub(crate) mod line_projection;
pub(crate) mod measure;
mod numbers;
mod ordinary;
pub(crate) mod pad_difference;
pub(crate) mod point_distance;
mod parts;
mod payload;
mod publish;
mod result;
pub(crate) mod separate;
mod shape;
pub(crate) mod similarity;
mod verify;
mod visit_input;
pub(crate) mod wire_runs;
mod wire_runs_check;
#[cfg(test)]
mod wire_runs_tests;

pub use contact_curves::{PublishedContactCurve, PublishedContactCurves};
pub use disk_union::publish_disk_union;
pub(crate) use contact_curves_publish::{PreparedContactCurves, contact_curve_publication_control_bytes, prepare_contact_curves};
pub use geometry::PublishedRegionGeometry;
pub use isolated::PublishedIsolatedContacts;
pub(crate) use isolated::{PreparedIsolatedContacts, isolated_publication_control_bytes, prepare_isolated_contacts};
pub use numbers::{RegionCoordinate, RegionPoint, RegionRational};
pub use ordinary::PublishedOrdinaryIntersection;
pub use parts::{PublishedRegionPart, PublishedRegionParts};
pub(crate) use parts::{PartsWriter, PreparedRegionParts, parts_control_bytes};
pub(crate) use ordinary::PreparedOrdinaryIntersection;
pub use publish::{publish_region, region_publication_allocation_bytes};
pub(crate) use publish::{PreparedRegion, prepare as prepare_region, window};
pub(crate) use publish::{empty_region_control_bytes,prepare_empty_region};
pub(crate) use publish::{cross_profile, orthogonal_strips};
pub use result::{PublishedRegion, PublishedRegionComponent, PublishedRegionEdge, PublishedRegionWalk};
