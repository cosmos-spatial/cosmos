use super::super::types::LifetimeKind;
use super::super::super::super::cost::arithmetic::{sum,maximum};
pub(super) const fn sources()->Option<[Option<u64>;6]>{
 let schema=match cosmos_index::u64_schema_support_costs::<LifetimeKind,LifetimeKind>(){Some(value)=>value,None=>return None};
 Some([cosmos_graph_schema::owned_source_tree_preflight_control_cost::<LifetimeKind>(),
 cosmos_graph_checker::owned_source_tree_query_planning_control_cost::<LifetimeKind>(),cosmos_runtime::resource_entry_static_control_cost::<u64>(),
 cosmos_memory::shared_control_layout_control_cost::<u64>(),cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u64>(),Some(schema.scalar)])
}
pub(super) const fn combine(parent:Option<u64>,sources:&[Option<u64>])->Option<u64>{sum(&[(1,parent),(1,maximum(sources))])}
pub(super) const fn static_cost()->Option<u64>{let sources=match sources(){Some(v)=>v,None=>return None};combine(super::frames::all(),&sources)}
/// 六来源含Checker对Read查询的结构包络；未知只在真实const拒绝。
pub(in crate::tree::owned::terminal::contract::lifetime) const fn require_lifetime_static()->u64{
 match static_cost(){Some(v)=>v,None=>panic!("SOURCE_TREE_LIFETIME_STATIC_UNSUPPORTED")}
}
