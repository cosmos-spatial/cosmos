//! GREEN阶段八父和十二来源；报价执行以E0_terminal,test独立覆盖。
use cosmos_foundation::{Error,ErrorCode,Result};
use super::super::{trace::{Trace,Expected},trace_cost};
use super::super::super::cost::arithmetic::{s,sum,maximum};
mod frames;
mod prepare_frame;
pub(in crate::renumbered_graph::terminal::contract) const fn held_values()->[Option<u64>;8]{[frames::outer(),frames::worker(),frames::settle(),frames::planner(),prepare_frame::prepare(),frames::query(),trace_cost::reset(),trace_cost::finish()]}
pub(in crate::renumbered_graph::terminal::contract) const fn called_values()->[Option<u64>;12]{[
 cosmos_graph_schema::directed_renumbered_graph_preflight_control_cost(),cosmos_memory::buffer_layout_for_capacity_control_cost::<u64>(),cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u64>(),cosmos_memory::shared_control_layout_control_cost::<u64>(),cosmos_runtime::resource_entry_static_control_cost::<u64>(),cosmos_foundation::cancellation_token_creation_control_cost(),cosmos_foundation::native_u64_checked_binary_control_cost(),cosmos_foundation::error_new_control_cost(),trace_cost::request(),super::super::super::cost::test_static_cover(),trace_cost::cell_replace::<Trace>(),sum(&[(1,s::<Trace>()),(1,s::<()>())])
]}
pub(in crate::renumbered_graph::terminal::contract) const fn static_parts()->Option<(u64,u64,u64)>{let h=held_values();let a=match sum(&[(1,h[0]),(1,h[1]),(1,h[2]),(1,h[3]),(1,h[4]),(1,h[5]),(1,h[6]),(1,h[7])]){Some(v)=>v,None=>return None};let k=match maximum(&called_values()){Some(v)=>v,None=>return None};let e0=match a.checked_add(k){Some(v)=>v,None=>return None};Some((a,k,e0))}
pub(in crate::renumbered_graph::terminal::contract) const fn require_green_cover()->u64{match static_parts(){Some((_,_,value))=>value,None=>panic!("图GREEN阶段静态支持未知")}}
/// 首句E0已由唯一outer消费，失败保留子报价Error；O(1)，没有申请/共享状态。
pub(in crate::renumbered_graph::terminal::contract) fn green_stage_control_cost()->Result<u64>{
 let held_option=const{match static_parts(){Some((a,_,_))=>Some(a),None=>None}};let held=match held_option{Some(matched)=>matched,None=>{let code=ErrorCode::RepresentationCapacityExceeded;let error=Error::new(code);return Err(error);}};
 let static_option=const{match static_parts(){Some((_,k,_))=>Some(k),None=>None}};let static_peak=match static_option{Some(matched)=>matched,None=>{let code=ErrorCode::RepresentationCapacityExceeded;let error=Error::new(code);return Err(error);}};
 let quoted=super::super::super::cost::terminal_control_cost();let child=match quoted{Ok(matched)=>matched,Err(error)=>return Err(error)};let larger=child>static_peak;let peak=if larger{child}else{static_peak};let checked=held.checked_add(peak);let total=match checked{Some(matched)=>matched,None=>{let code=ErrorCode::RepresentationCapacityExceeded;let error=Error::new(code);return Err(error);}};Ok(total)
}
