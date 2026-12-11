//! 所有24直接来源完整成功后才取峰值；E0不读取业务报价，强制const消费。
use cosmos_foundation::{Error,Result as R,CancellationToken as Tok};
use cosmos_graph_checker::PreparedDirectedRenumberedGraph as Prep;
use super::{arithmetic::{s,sum,maximum},frames as f,planning_frames as p,entry_frames as e};
use super::super::super::observed_cost as o;
pub(in crate::renumbered_graph::terminal) const fn held_values()->[Option<u64>;25]{[
 o::length_fact(),o::number_fact(),o::endpoint_input(),o::topology_input(),o::origins_input(),o::scalar_input(),o::origin_column_input(),o::reference_input(),o::record_first_failure(),f::normalize(),f::error_facts(),o::request_topology_input(),o::candidate_trigger(),p::borrowed(),p::workspace(),p::dynamic(),p::plan(),p::inputs(),f::finish(),f::before_facts(),f::after_facts(),f::before(),f::after(),f::query(),e::entry()
]}
const fn observe()->Option<u64>{sum(&[(1,s::<Tok>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<R<()>>()),(1,maximum(&[cosmos_foundation::cancellation_token_control_cost(),cosmos_foundation::error_new_control_cost()]))])}
const fn bitmap_bytes()->Option<u64>{match cosmos_index::u8_bitmap_check_support_costs(){Some(record)=>Some(record.bytes),None=>None}}
pub(in crate::renumbered_graph::terminal) const fn called_values()->[Option<u64>;24]{[
 cosmos_foundation::cancellation_token_creation_control_cost(),observe(),cosmos_foundation::error_new_control_cost(),cosmos_foundation::checked_usize_to_u64_control_cost(),cosmos_foundation::checked_u64_binary_control_cost(),
 cosmos_memory::buffer_layout_for_capacity_control_cost::<u64>(),cosmos_memory::buffer_layout_for_capacity_control_cost::<u8>(),cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u64>(),cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u8>(),cosmos_memory::shared_control_layout_control_cost::<u64>(),bitmap_bytes(),
 crate::borrowed_bytes::u64_slice_range_control_cost(),crate::borrowed_bytes::u8_slice_range_control_cost(),crate::borrowed_bytes::cancellation_range_control_cost(),crate::borrowed_bytes::union_eighteen_control_cost(),
 cosmos_runtime::resource_entry_static_control_cost::<u64>(),cosmos_diagnostics::terminal_failure_report_control_cost(),sum(&[(1,s::<&[u64]>()),(1,s::<usize>())]),sum(&[(1,s::<&[u8]>()),(1,s::<usize>())]),
 cosmos_graph_schema::directed_renumbered_graph_preflight_control_cost(),cosmos_graph_producer::directed_renumbered_graph_query_planning_control_cost(),cosmos_graph_checker::directed_renumbered_graph_query_planning_control_cost(),crate::renumbered_graph::cost::preflight_control_cost(),sum(&[(1,s::<Prep>()),(1,s::<()>())])
]}
/// N/M固定的纯const组合接缝；未知先于系数，非主导未知及任一和溢出均None。
pub(in crate::renumbered_graph::terminal) const fn combine(held:&[Option<u64>;25],called:&[Option<u64>;24])->Option<(u64,u64,u64)>{
 let mut at=0;let mut a=0_u64;while at<held.len(){let value=match held[at]{Some(v)=>v,None=>return None};a=match a.checked_add(value){Some(v)=>v,None=>return None};at+=1;}
 let k=match maximum(called){Some(v)=>v,None=>return None};let e0=match a.checked_add(k){Some(v)=>v,None=>return None};Some((a,k,e0))
}
pub(in crate::renumbered_graph::terminal) const fn static_parts()->Option<(u64,u64,u64)>{combine(&held_values(),&called_values())}
const fn require(){match static_parts(){Some(_)=>(),None=>panic!("完整图终止入口静态支持未知或溢出")}}
pub(in crate::renumbered_graph::terminal) const TERMINAL_STATIC_SUPPORTED:()=require();
const _:()=TERMINAL_STATIC_SUPPORTED;
