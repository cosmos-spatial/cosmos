//! 两批圆端直段之间的闭盒枚举、独立精确净距核验及冻结发布。

mod check;
mod count;
mod distance;
mod entry;
mod kind;
mod order;
mod query;
mod result;

pub use entry::publish_round_segment_clearances;
pub use kind::RoundSegmentClearanceKind;
pub use result::{RoundSegmentClearance, RoundSegmentClearanceCost, RoundSegmentClearances};
pub(crate) use entry::borrowed_bytes;
pub(crate) use distance::{center_order, relation};
