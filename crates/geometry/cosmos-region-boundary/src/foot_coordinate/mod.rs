//! 在同一精确参数上对有限足点作坐标比较。只提供局部数学谓词。

mod arithmetic;
mod circular;
mod compare;
mod distance;
mod expression;
mod metric;
mod native;
mod homogeneous;
mod point_order;
mod shifted;
mod value;

pub use compare::{compare, words};
pub use circular::{circular_distance_words, compare_directions};
pub use distance::{compare_distance, compare_projections, distance_words};
pub use expression::{Image, Measure, Source};
pub use native::try_fixed_distance;
pub use shifted::{compare_shifted, shifted_words};
pub use point_order::{compare_point_order, point_order_words};
