//! 仅向跨库桥接方提供计入外层控制的同义入口，不向 Rust SDK 增加可调工作集。
pub use super::entry::project_parts;
pub use super::lift::entry::from_ordinary;
pub use super::gap::entry::{compare_gap, closest_span};
pub use super::reframe::entry::reframe;
pub use super::scalar::{compare_parameters, compare_integer};
pub use super::section::entry::section;
pub use super::sets::entry::{unite, intersect};
pub use super::width::{ProjectionMinimum, ProjectionWidthKind, algebraic_minimum_width, ordinary_minimum_width};
