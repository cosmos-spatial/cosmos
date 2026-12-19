//! 已发布代数闭材料在有理直线上的精确投影。
mod adapt;
mod candidate;
mod check;
mod compact;
mod encoding;
mod enclosure;
mod entry;
mod gap;
mod lift;
pub mod operations;
mod reframe;
mod result;
mod rows;
mod scalar;
mod section;
mod sets;
mod verify_edge;
mod width;
#[cfg(test)]
mod tests;

pub use entry::project_published_algebraic_region;
pub use result::{
    AlgebraicProjectedInterval, AlgebraicProjectionFrameView, AlgebraicProjectionGap, PublishedAlgebraicProjection,
};
pub use scalar::AlgebraicProjectedScalar;
