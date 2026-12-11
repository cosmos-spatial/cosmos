#![no_std]
#![forbid(unsafe_code)]

//! 从真实来源构造完整、未认证的单块有向图 CSR 或静态源树。
//! 成功仅完成 Building，不签发 Checker、封存或发布资格。

mod checked;
mod access;
mod copy_count;
mod prefix;
mod reverse;
mod restore;
mod build;
mod cost;
mod tree;
#[cfg(test)]
mod step_contract;

pub use build::build_directed_topology_csr;
pub use cost::directed_topology_producer_control_cost;
pub use tree::{build_source_tree, source_tree_producer_control_cost};
pub use tree::{build_owned_source_tree, owned_source_tree_producer_control_cost};

mod u64_columns;
mod origins;
pub use origins::{build_directed_origins,directed_origins_producer_control_cost};
pub use u64_columns::{build_directed_u64_columns,directed_u64_columns_producer_control_cost};
mod reference_columns;
pub use reference_columns::{build_directed_reference_columns,directed_reference_columns_producer_control_cost};
mod endpoint_columns;
pub use endpoint_columns::{build_directed_renumbered_endpoints,directed_renumbered_endpoints_producer_control_cost};

pub use tree::owned_source_tree_query_planning_control_cost;

pub use cost::directed_renumbered_graph_query_planning_control_cost;
