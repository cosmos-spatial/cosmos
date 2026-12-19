//! 已发布的同帧参数集合并、普通交与最短连接段。
mod closest;
mod check;
mod entry;
pub use closest::closest_projection_span;
pub use entry::{intersect_projections, unite_projections};
mod merge;
pub(super) use entry::{borrowed, same_frame};
mod operation;
pub(crate) use operation::Operation as ProjectionSetOperation;
#[cfg(test)]
mod tests;
