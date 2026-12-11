//! u8位图检查支持的六字段数值投影登记，不签发位图或检查能力。

mod record;
mod inputs;
mod aggregate;
mod query;
#[cfg(test)]
mod contract;

pub use record::U8BitmapCheckSupportCosts;
pub use query::u8_bitmap_check_support_costs;
