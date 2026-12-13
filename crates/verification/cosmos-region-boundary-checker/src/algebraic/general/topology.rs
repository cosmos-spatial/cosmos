//! 以真实切向环序嵌入已细分原子边，传播开面覆盖数。
mod absolute;
mod components;
mod boundary;
mod circles;
mod coverage;
mod germ;
mod material;
pub(super) mod ray;
pub(super) mod regions;
mod rotation;
mod runs;
mod symbol;

pub(super) use coverage::{Coverage, ordered};
pub(super) use boundary::Boundary;
pub(super) use ray::borrowed_edge;
pub(super) use runs::Runs;
pub(super) use circles::full_circle_anchors;
pub(super) use circles::circle_anchors;
pub(super) use material::verify_successors;
