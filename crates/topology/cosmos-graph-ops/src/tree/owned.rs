//! 单块独立源树的受控组合：临时生产、最终复制、联合检查及共享准备。
mod plan;
mod prepare;
mod produce;
mod copy;
mod check;
mod cost;
mod failure;
mod terminal;
pub use terminal::{create_owned_source_tree,create_owned_source_tree_with_cancellation};
#[cfg(test)]
mod contract;
pub use prepare::prepare_owned_source_tree_result;
pub use cost::owned_source_tree_operation_control_cost;
