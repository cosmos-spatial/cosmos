#![no_std]
#![forbid(unsafe_code)]

//! 独立检查真实 Frozen CSR，保持同一资格链并完成最终共享发布。

mod checked;
mod common;
mod offsets;
mod rows;
mod cost;
mod tree;
mod endpoint_renumbering;

pub use checked::{CheckedDirectedTopology, PreparedDirectedTopology, DirectedTopologyResult,
    check_directed_topology_csr, directed_topology_result_control_cost};
pub use cost::directed_topology_checker_control_cost;
pub use endpoint_renumbering::{check_directed_endpoint_renumbering, directed_endpoint_renumbering_control_cost};
pub use tree::{CheckedSourceTree, check_source_tree, source_tree_checker_control_cost,
    SourceTreeNodePosition, SourceTreeNodeKind, source_tree_read_control_cost};

mod u64_columns;
mod origins;
pub use origins::{check_directed_origins_renumbering,directed_origins_renumbering_control_cost};
pub use u64_columns::{check_directed_u64_columns_renumbering,directed_u64_columns_renumbering_control_cost};
mod reference_columns;
mod renumbered_graph;
pub use renumbered_graph::{CheckedDirectedRenumberedGraph,PreparedDirectedRenumberedGraph,DirectedRenumberedGraphResult,DirectedRenumberedGraphReader,check_directed_renumbered_graph,directed_renumbered_graph_checker_control_cost,directed_renumbered_graph_result_control_cost};
pub use reference_columns::{check_directed_reference_columns_renumbering,directed_reference_columns_renumbering_control_cost};

pub use tree::{CheckedOwnedSourceTree, PreparedOwnedSourceTree, OwnedSourceTreeResult, OwnedSourceTreeReader, OwnedSourceTreeNodePosition, OwnedSourceTreeNodeKind, check_owned_source_tree, owned_source_tree_checker_control_cost, owned_source_tree_result_control_cost, owned_source_tree_read_control_cost};


pub use tree::owned_source_tree_query_planning_control_cost;

pub use renumbered_graph::directed_renumbered_graph_query_planning_control_cost;
