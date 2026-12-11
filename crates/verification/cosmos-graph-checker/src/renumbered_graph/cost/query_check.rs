use cosmos_foundation::{Error,ErrorCode,Result};
/// 全部新父加完整旧串行子链严格峰值，未知/溢出拒绝；O(1)，无申请。
/// 不含调用宿主、动态载荷、机器栈或平台内部成本，不签预算准入。
pub fn directed_renumbered_graph_checker_control_cost()->Result<u64>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric=const{super::frames_check::all()}.ok_or(size_error);let parent=numeric?;
    numeric=const{super::support::checker()}.ok_or(size_error);let support=numeric?;
    let mut child=support;let mut candidate;let mut larger;let checked;
    numeric=cosmos_graph_schema::directed_renumbered_graph_schema_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_graph_schema::directed_topology_schema_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_graph_schema::vertex_u64_property_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_graph_schema::edge_u64_property_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_graph_schema::directed_origins_schema_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_graph_schema::directed_reference_property_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_index::permutation_control_cost::<cosmos_graph_schema::VertexKind>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_index::permutation_control_cost::<cosmos_graph_schema::EdgeKind>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=crate::directed_u64_columns_renumbering_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=crate::directed_origins_renumbering_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=crate::directed_reference_columns_renumbering_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=crate::directed_topology_checker_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_runtime::resource_entry_control_cost::<u64>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_runtime::resource_entry_control_cost::<u8>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    checked=parent.checked_add(child);numeric=checked.ok_or(size_error);numeric
}
