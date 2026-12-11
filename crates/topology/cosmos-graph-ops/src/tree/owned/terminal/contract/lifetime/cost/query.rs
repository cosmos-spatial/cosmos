use cosmos_foundation::Result;
use super::super::types::LifetimeKind;
/// 尚无G时执行真实三个业务查询；其查询自身已受E0独立覆盖，全部成功才交出读计划。
pub(in crate::tree::owned::terminal::contract::lifetime) fn control_cost()->Result<u64>{
 let base:u64=const{super::static_support::require_lifetime_static()};
 let quoted_read=cosmos_graph_checker::owned_source_tree_read_control_cost::<LifetimeKind>();let read=match quoted_read{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let quoted_result=cosmos_graph_checker::owned_source_tree_result_control_cost::<LifetimeKind>();let result=match quoted_result{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let quoted_entry=cosmos_runtime::resource_entry_control_cost::<u64>();let entry=match quoted_entry{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let mut child=read;let mut larger=result>child;if larger{child=result;}larger=entry>child;if larger{child=entry;}
 let combined=super::add(base,child);combined
}
