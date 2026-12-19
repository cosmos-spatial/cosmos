//! 单份投影和真实截面的最小正占用宽度或内部间隙查询。
mod check;
mod entry;
mod input;
mod ordinary;
mod result;
#[cfg(test)]
mod tests;

pub use cosmos_region_boundary::line_projection::ProjectionWidthKind;
pub use entry::{algebraic_minimum_width,ordinary_minimum_width};
pub use result::ProjectionMinimum;
