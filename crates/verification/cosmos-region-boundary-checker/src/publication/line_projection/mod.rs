//! 投影原片、认证真实闭覆盖并提交自持的一维精确度量结果。

pub(in crate::publication) mod arena;
mod check;
mod edge_check;
mod entry;
mod equation;
mod evaluate;
mod frame;
mod narrow;
mod result;
pub(in crate::publication) mod scalar;
mod source;

#[cfg(test)]
mod tests;

pub use entry::{project_published_region, project_published_wire};
pub use frame::LineProjectionFrame;
pub use result::{LineProjectionCost, LineProjectionFrameView, ProjectedInterval, PublishedLineProjection};
