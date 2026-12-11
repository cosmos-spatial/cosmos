#![no_std]
#![forbid(unsafe_code)]

//! 单块CSR的真实生产、独立检查与共享准备，以及调用内已检源树组合。
//! 图结果最终发布由Prepared裁决；旧build_checked_source_tree结果继续借用Source、输入和ledger。
//! create_owned_source_tree及取消版本返回独立拥有结果，不借输入、Source、State或ledger。

mod prepare;
mod cost;
mod renumbered_graph;
pub use renumbered_graph::{prepare_directed_renumbered_graph_result,directed_renumbered_graph_operation_control_cost,renumber_directed_graph};
mod tree;
mod borrowed_bytes;
pub use tree::{create_owned_source_tree,create_owned_source_tree_with_cancellation};
pub use prepare::prepare_directed_topology_result;
pub use cost::directed_topology_operation_control_cost;
pub use tree::{build_checked_source_tree, source_tree_build_checked_control_cost};
pub use tree::{prepare_owned_source_tree_result, owned_source_tree_operation_control_cost};

#[cfg(test)]
mod u64_columns_contract;
#[cfg(test)]
mod origins_contract;

#[cfg(test)]
mod reference_columns_contract;
#[cfg(test)]
mod endpoint_columns_contract;
