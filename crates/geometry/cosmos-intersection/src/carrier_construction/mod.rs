//! 有理载体准入及可用原输入回核的局部依据。

mod centered_circle;
mod circle_elimination;
pub(crate) mod circle_equations;
mod circle_witness;
mod line;
mod rational_circle;
mod three_circle;

pub use centered_circle::{circle_from_center_point, verify_center_point_circle_denial};
pub use circle_witness::verify_circle_contradiction;
pub use line::{line_through_two_points, verify_two_point_line_denial};
pub use three_circle::circle_through_three_points;
