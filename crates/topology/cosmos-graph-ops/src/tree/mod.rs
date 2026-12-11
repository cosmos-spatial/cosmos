//! 源树的真实生产、封存及独立检查组合。
//! 旧build_checked_source_tree结果继续借用Source、输入和ledger；新create及取消版本返回独立拥有结果。
mod build;
mod plan;
mod produce;
mod check;
mod checked;
mod cost;
mod owned;
pub use owned::{create_owned_source_tree,create_owned_source_tree_with_cancellation};
pub use owned::{prepare_owned_source_tree_result, owned_source_tree_operation_control_cost};
#[cfg(test)]
mod contract;

#[cfg(test)]
use plan::Plan;
pub use build::build_checked_source_tree;
pub use cost::source_tree_build_checked_control_cost;
