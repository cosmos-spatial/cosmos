//! 整纳米线弧共用转接。区域与曲线支撑各自保留几何和签发职责。

mod adapt;
mod borrowed;
mod fragment;
mod input;
mod support;

pub use adapt::{integer_contour_control_bytes, with_integer_contours};
pub use borrowed::measure_integer_contours;
pub use fragment::{DirectedFragment, validate_directed_fragment};
pub use input::{DirectedContour, IntegerContours};
pub use support::publish_integer_support;
pub(crate) use support::integer_contour_ledger;
