//! 本调用借入地址字节并集；树两槽及完整图十八槽消费者。
mod arithmetic;
mod range;
mod union;
mod cost;
pub(crate) use range::{BorrowedByteRange, u64_slice_range, u8_slice_range, cancellation_range};
pub(crate) use union::{union_two,union_eighteen};
pub(crate) use cost::{u64_slice_range_control_cost,u8_slice_range_control_cost,cancellation_range_control_cost,union_two_control_cost,union_eighteen_control_cost};
