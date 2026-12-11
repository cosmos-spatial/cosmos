use cosmos_foundation::{CancellationState,CancellationToken,Result};
use cosmos_graph_checker::DirectedRenumberedGraphResult;
use cosmos_runtime::ResourceLedger;
use cosmos_diagnostics::{Module,Site,Position,Trigger,NumberFact};
use super::{raw::RawGraphInputs,planning_types::PlanningProgress};
use super::super::{observed::record_first_failure,observed_input::topology_input,checked::observe};

/// 由n/r、十七完整片及可选停止状态构造独立拥有的完整图重编号结果。
/// 先观察取消，再计真实借入并集、规划和唯一账目；Source/R/Request身份沿稳定09G核验。
/// 任一失败保持原Error，所有未发布owner实际回收后才seal/snapshot/一次报告；seal错优先。
/// 初始取消静默；成功finish后只无失败包装返回，结果不借输入/state/ledger。
/// 精确整数，无容差或退化简化；允许只读别名，自环/平行边/空域及有序重复来源保持。
/// 时间O(n+m+LV+LE)，控制O(1)，动态D按同时存活计；无unsafe/回调/可写共享。
pub fn renumber_directed_graph(n:u64,r:u64,sources:&[u64],targets:&[u64],p_v:&[u64],p_e:&[u64],vertex_full:&[u64],vertex_present:&[u8],vertex_partial:&[u64],edge_full:&[u64],edge_present:&[u8],edge_partial:&[u64],vertex_origin_offsets:&[u64],vertex_origin_targets:&[u64],edge_origin_offsets:&[u64],edge_origin_targets:&[u64],edge_vertex_targets:&[u64],vertex_edge_present:&[u8],vertex_edge_targets:&[u64],cancellation:Option<&CancellationState>)->Result<DirectedRenumberedGraphResult>{
 let _static_supported=const{super::cost::TERMINAL_STATIC_SUPPORTED};
 let token=match cancellation{Some(state)=>state.token(),None=>CancellationToken::empty()};
 let initial=observe(token);match initial{Ok(())=>{},Err(initial_error)=>return Err(initial_error)}
 let raw=RawGraphInputs{n,r,sources,targets,p_v,p_e,vertex_full,vertex_present,vertex_partial,edge_full,edge_present,edge_partial,vertex_origin_offsets,vertex_origin_targets,edge_origin_offsets,edge_origin_targets,edge_vertex_targets,vertex_edge_present,vertex_edge_targets};let raw_ref=&raw;
 let plan={
  let borrowed=None;let control=None;let dynamic_peak=None;let limit=None;let mut progress=PlanningProgress{borrowed,control,dynamic_peak,limit};let mut observed=None;
  let progress_ref=&mut progress;let observed_ref=&mut observed;let planned=super::planning::plan_call(raw_ref,cancellation,progress_ref,observed_ref);
  match planned{Ok(matched_plan)=>matched_plan,Err(error)=>return super::terminate::terminate_before_ledger(error,observed,progress)}
 };
 let admitted=ResourceLedger::new(plan.borrowed,plan.control,plan.limit,plan.limit);
 let ledger=match admitted{Ok(matched_ledger)=>matched_ledger,Err(error)=>{
  let borrowed=Some(plan.borrowed);let control=Some(plan.control);let dynamic_peak=Some(plan.dynamic_peak);let limit=Some(plan.limit);let progress=PlanningProgress{borrowed,control,dynamic_peak,limit};let mut observed=None;
  let record_slot=&mut observed;let module=Module::Runtime;let site=Site::ResourceAdmission;let position=Position::Unavailable;let trigger=Trigger::Unavailable;let current_request=NumberFact::Unavailable;
  let n_argument=raw.n;let m_argument=cosmos_foundation::checked::checked_usize_to_u64(raw.sources.len());let p_v_len=raw.p_v.len();let p_e_len=raw.p_e.len();let input=topology_input(n_argument,m_argument,p_v_len,p_e_len);
  record_first_failure(record_slot,module,site,position,trigger,input,current_request);return super::terminate::terminate_before_ledger(error,observed,progress);
 }};let ledger_ref=&ledger;
 let mut observed=None;let observed_ref=&mut observed;
 let prepared=super::inputs::prepare_inputs_for_terminal(raw_ref,ledger_ref,token,observed_ref);
 #[cfg(test)] let trace=None;
 match prepared{
  Ok(matched_prepared)=>super::finish::finish_prepared(matched_prepared,raw_ref,ledger_ref,token,plan.dynamic_peak,#[cfg(test)] trace),
  Err(error)=>super::terminate::terminate_after_cleanup(error,observed,ledger_ref,plan.dynamic_peak,#[cfg(test)] trace),
 }
}
