//! RBF05A控制成本的模块登记与受控导出。

#[macro_use]
pub(crate) mod arithmetic;
pub(crate) mod domain;
mod algorithm;
pub(crate) mod layout;
pub(crate) mod leaves;
pub(crate) mod loan;
pub(crate) mod old_query;
pub(crate) mod source;
pub(crate) mod planning_leaves;
mod query;
mod preflight;
#[cfg(test)]
pub(crate) mod contract;

pub use query::{u64_index_control_cost, u64_index_static_control_cost};
pub use preflight::u64_source_preflight_control_cost;
pub(crate) use algorithm::prefix_cost;
