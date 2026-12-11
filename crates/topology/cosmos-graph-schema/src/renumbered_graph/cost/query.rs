use cosmos_foundation::{Error,ErrorCode,Result};
/// 全部新父加完整旧子链严格峰值；失败不产生报价，O(1)，无申请/共享写。
/// 不含动态载荷、宿主、机器栈或平台内部成本，不签预算准入。
pub fn directed_renumbered_graph_schema_control_cost()->Result<u64>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric=const{super::frames::all()}.ok_or(size_error);let parent=numeric?;
    numeric=const{super::support::quote()}.ok_or(size_error);let support=numeric?;
    let mut child=support;let mut candidate;let mut larger;let checked;
    numeric=crate::directed_topology_schema_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=crate::vertex_u64_property_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=crate::edge_u64_property_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=crate::directed_origins_schema_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    numeric=crate::directed_reference_property_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    checked=parent.checked_add(child);numeric=checked.ok_or(size_error);numeric
}
