//! 最终入口费用登记；静态覆盖与运行期业务报价分离。
mod frames_entry;
mod frames_planning;
mod frames_terminal;
pub(super) mod arithmetic;
mod gate;
mod static_support;
mod query;
pub(super) use static_support::require_entry_cover;
pub(super) use query::creation_control_cost;
#[cfg(test)]
pub(super) mod test;
