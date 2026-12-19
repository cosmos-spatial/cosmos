//! 投影原片、认证真实闭覆盖并提交自持的一维精确度量结果。

pub(in crate::publication) mod arena;
mod check;
mod curve_source;
mod edge_check;
mod entry;
mod equation;
mod evaluate;
mod frame;
mod gap;
mod narrow;
mod parts;
mod point_source;
#[cfg(test)]
mod parts_tests;
#[cfg(test)]
mod point_tests;
mod reframe;
mod result;
pub(in crate::publication) mod scalar;
mod sets;
mod single;
mod source;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod wire_tests;

pub use entry::{project_published_region, project_published_wire};
pub(crate) use entry::{frame_inputs, include_image_frame, validate_frame};
pub use frame::LineProjectionFrame;
pub use gap::compare_projection_gap;
pub use reframe::reframe_projection;
pub(crate) use sets::ProjectionSetOperation;
pub use sets::{closest_projection_span, intersect_projections, unite_projections};
pub use single::ProjectionPart;
pub use parts::{project_ordinary_parts, project_wire_parts};
pub use result::{LineProjectionCost, LineProjectionFrameView, ProjectedInterval, ProjectionGap, PublishedLineProjection};
