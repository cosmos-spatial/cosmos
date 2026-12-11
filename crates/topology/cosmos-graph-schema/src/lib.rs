#![no_std]
#![forbid(unsafe_code)]

//! 有限有向多重图及源树的真实来源、固定单块布局及未认证只读候选。
//! 解码不签发结构检查、永久封存或结果发布资格。

mod kind;
mod common;
mod source;
mod topology;
mod cost;
mod tree;
mod vertex_property;

pub use kind::{VertexKind, EdgeKind};
pub use source::DirectedGraphSource;
pub use topology::{DirectedTopologyCsrLayout, TopologyCsrCandidateView};
pub use cost::directed_topology_schema_control_cost;
pub use tree::{SourceTreeLayout, SourceTreeCandidateView, source_tree_schema_control_cost};
pub use tree::{OwnedSourceTreeLayout, OwnedSourceTreeCandidateView, decode_owned_source_tree, owned_source_tree_schema_control_cost};
pub use vertex_property::{VertexU64PropertyView, PartialVertexU64PropertyView, vertex_u64_property_control_cost};

mod property_presence;
mod renumbered_graph;
pub use renumbered_graph::{DirectedRenumberingRequest, DirectedRenumberedGraphLayout, DirectedRenumberedGraphCandidateView, directed_renumbered_graph_schema_control_cost};
mod original_source_kind;
mod origins;
pub use original_source_kind::OriginalSourceKind;
pub use origins::{VertexOriginsView,EdgeOriginsView,directed_origins_schema_control_cost};
mod edge_property;
pub use edge_property::{EdgeU64PropertyView,PartialEdgeU64PropertyView,edge_u64_property_control_cost};
mod reference_property;
pub use reference_property::{EdgeVertexReferenceView,PartialVertexEdgeReferenceView,directed_reference_property_control_cost};

pub use tree::owned_source_tree_preflight_control_cost;

pub use renumbered_graph::directed_renumbered_graph_preflight_control_cost;
