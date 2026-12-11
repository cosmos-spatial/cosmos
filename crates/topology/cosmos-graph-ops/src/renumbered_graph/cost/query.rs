use cosmos_foundation::{Error,ErrorCode,Result};
/// 全部真实新父加严格串行子链峰值，全部未知和溢出拒绝；O(1)，无申请。
/// 这里只计控制工作集，不包含外借输入、动态载荷、宿主或机器栈，不签准入。
pub fn directed_renumbered_graph_operation_control_cost()->Result<u64>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric=const{super::frames::all()}.ok_or(size_error);let parent=numeric?;
    numeric=const{super::support::quote()}.ok_or(size_error);let support=numeric?;
    let mut child=support;let mut candidate;let mut larger;let checked;
    numeric=cosmos_graph_schema::directed_renumbered_graph_schema_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_graph_checker::directed_renumbered_graph_checker_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_graph_checker::directed_renumbered_graph_result_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_graph_producer::directed_topology_producer_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_graph_producer::directed_u64_columns_producer_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_graph_producer::directed_origins_producer_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_graph_producer::directed_reference_columns_producer_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_graph_producer::directed_renumbered_endpoints_producer_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_graph_checker::directed_endpoint_renumbering_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_index::permutation_control_cost::<cosmos_graph_schema::VertexKind>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_index::permutation_control_cost::<cosmos_graph_schema::EdgeKind>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_runtime::resource_entry_control_cost::<u64>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_runtime::resource_entry_control_cost::<u8>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_runtime::two_buffer_control_cost::<u64>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_runtime::two_buffer_control_cost::<u8>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    checked=parent.checked_add(child);numeric=checked.ok_or(size_error);numeric
}
