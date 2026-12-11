//! 测试态观察增量登记；生产构建不进入本模块。
mod frames;
mod static_support;
mod query;
#[cfg(test)]
mod contract;
pub(in crate::tree::owned::terminal) use query::test_creation_control_cost;
pub(in crate::tree::owned::terminal) use static_support::require_test_cover;
