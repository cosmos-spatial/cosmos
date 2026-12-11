use super::{frames_entry as e,frames_planning as p,frames_terminal as t,arithmetic::{sum,maximum}};
use super::super::super::cost::frames as own;
/// 31父唯一表；共享Note/生产父由原owned费用单源提供，全部const。
pub(super) const fn local_terms<K>()->[(u64,Option<u64>);31]{[
(1,e::create::<K>()),(1,e::create_cancel::<K>()),(1,e::entry::<K>()),
(1,own::error_facts::<K>()),(1,own::failure_at::<K>()),(1,own::observe_at::<K>()),
(1,p::new_progress::<K>()),(1,t::number_fact::<K>()),(1,t::source_tree_input::<K>()),
(1,p::borrowed::<K>()),(1,p::prepare_input::<K>()),(1,p::capture_shape::<K>()),(1,p::checked_plan_add::<K>()),(1,p::plan_entry::<K>()),
(1,own::prepare_planned::<K>()),(1,own::prepare_for_entry::<K>()),(1,own::prepare::<K>()),(1,own::produce::<K>()),(1,own::check::<K>()),(1,own::prepare_checked::<K>()),
(1,t::finish_prepared::<K>()),(1,t::finish_before::<K>()),(1,t::finish_after::<K>()),(1,t::before_facts::<K>()),(1,t::after_facts::<K>()),(1,t::creation_cost::<K>()),
(1,e::drop_source::<K>()),(1,own::drop_frozen()),(1,own::drop_building()),(1,own::drop_checked::<K>()),(1,e::drop_prepared::<K>())]}
/// 16直接来源，全量传递子图由已批preflight保持，不以业务parent成功为前件。
pub(super) const fn sources<K>()->[Option<u64>;16]{[
cosmos_foundation::error_new_control_cost(),cosmos_foundation::checked_usize_to_u64_control_cost(),cosmos_foundation::checked_u64_binary_control_cost(),cosmos_foundation::cancellation_token_control_cost(),cosmos_foundation::cancellation_token_creation_control_cost(),
crate::borrowed_bytes::u64_slice_range_control_cost(),crate::borrowed_bytes::cancellation_range_control_cost(),crate::borrowed_bytes::union_two_control_cost(),
cosmos_index::u64_source_preflight_control_cost::<K>(),cosmos_graph_schema::owned_source_tree_preflight_control_cost::<K>(),
crate::tree::owned::cost::preflight_control_cost::<K>(),cosmos_runtime::resource_entry_static_control_cost::<u64>(),
cosmos_memory::shared_control_layout_control_cost::<u64>(),cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u64>(),cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u8>(),cosmos_diagnostics::terminal_failure_report_control_cost()]}
/// 返回本地和、子峰及E0，任何未知/溢出整体None。O(1)，仅const。
pub(super) const fn entry_static_parts<K>()->Option<(u64,u64,u64)>{
 let a=match sum(&local_terms::<K>()){Some(v)=>v,None=>return None};
 let q=match maximum(&sources::<K>()){Some(v)=>v,None=>return None};
 let e=match a.checked_add(q){Some(v)=>v,None=>return None};Some((a,q,e))
}
pub(in crate::tree::owned::terminal) const fn require_entry_cover<K>()->u64{
 super::gate::require_supported(match entry_static_parts::<K>(){Some((_,_,e))=>Some(e),None=>None})
}
