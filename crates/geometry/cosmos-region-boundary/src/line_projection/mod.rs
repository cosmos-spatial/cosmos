//! 生成区间、参数变换、同帧闭并交和最短连接。结果均为候选，不授予发布资格。
mod convert;
mod gap;
mod image;
mod measure;
mod rows;
mod sets;
mod union;
mod width;
mod width_kind;
pub use convert::{Change, lift};
pub use gap::{closest, threshold};
pub use image::{curve, point};
pub use measure::occupied_length;
pub use rows::{Intervals, Metric};
pub use sets::{intersect, unite};
pub use union::coalesce;
pub use width::minimum_width;
pub use width_kind::ProjectionWidthKind;
