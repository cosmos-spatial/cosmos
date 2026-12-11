//! RBF05B具名控制帧的登记与受控查询导出。

pub(crate) mod bitmap;
mod algorithm;
mod query;
pub(crate) mod read;
mod read_support;
mod read_support_record;
#[cfg(test)]
mod contract;

pub use query::permutation_control_cost;
pub use read_support::permutation_read_support_costs;
pub use read_support_record::PermutationReadSupportCosts;
pub(crate) use query::compute as checked_permutation_cost;

mod to_old_support;
pub use to_old_support::permutation_to_old_control_cost;
