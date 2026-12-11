use cosmos_foundation::{Error,ErrorCode,Result};
/// 全部新父加完整旧串行子链严格峰值，未知/溢出拒绝；O(1)，无申请。
/// 不含调用宿主、动态载荷、机器栈或平台内部成本，不签预算准入。
pub fn directed_renumbered_graph_result_control_cost()->Result<u64>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric=const{super::frames_publish::all()}.ok_or(size_error);let parent=numeric?;
    numeric=const{super::support::result()}.ok_or(size_error);let support=numeric?;
    let mut child=support;let mut candidate;let mut larger;let checked;
    numeric=cosmos_graph_schema::directed_renumbered_graph_schema_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_graph_schema::directed_topology_schema_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_graph_schema::directed_origins_schema_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=cosmos_runtime::shared_result_control_cost::<u64>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    checked=parent.checked_add(child);numeric=checked.ok_or(size_error);numeric
}
