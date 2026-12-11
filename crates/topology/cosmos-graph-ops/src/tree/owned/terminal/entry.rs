use cosmos_foundation::{CancellationState,CancellationToken,Result};
use cosmos_diagnostics::{Site,Position,Trigger,NumberFact,MissingFact};
use cosmos_graph_checker::OwnedSourceTreeResult;
use cosmos_runtime::ResourceLedger;
use super::{types::{new_planning_progress,TreeEntryPlan},input::prepare_input,plan::plan_entry,publish::finish_prepared,terminate::{finish_before_ledger,finish_after_ledger},super::{failure::{failure_at,observe_at},prepare::prepare_for_entry}};
/// 从完整u64键切片创建独立拥有结果；重复按occurrence，空输入合法。
/// K仅类型域，无Copy/Clone/'static约束；结果不借输入/State/Source/ledger。
/// n为键数，O(n)时间、O(1)控制及受检D；失败清理后一次报告，当前Windows x64 MSVC。
pub fn create_owned_source_tree<K>(keys:&[u64])->Result<OwnedSourceTreeResult<K>>{
 let cancellation=None;create_owned_source_tree_impl(keys,cancellation)
}
/// 使用调用方原State；检查点只观察同一Token，不重置或注册回调。
/// 同普通入口资源/精度/退化合同；允许其它线程请求取消，输入保活至返回。
pub fn create_owned_source_tree_with_cancellation<K>(keys:&[u64],state:&CancellationState)->Result<OwnedSourceTreeResult<K>>{
 let cancellation=Some(state);create_owned_source_tree_impl(keys,cancellation)
}
/// 唯一最终入口：账前固定覆盖→唯一规划/账目→单一worker→发布或完整终止。
/// Source在完整TreeResult消费后显式结束；成功发布后没有可失败业务尾部。
fn create_owned_source_tree_impl<K>(keys:&[u64],cancellation:Option<&CancellationState>)->Result<OwnedSourceTreeResult<K>>{
 #[cfg(not(test))]
 let _entry_cover:u64=const{super::cost::require_entry_cover::<K>()};
 #[cfg(test)]
 let _entry_cover:u64=const{super::cost::test::require_test_cover::<K>()};
 #[cfg(test)]
 let trace:core::cell::Cell<super::observation::Trace>=const{core::cell::Cell::new(super::observation::Trace::disabled())};
 #[cfg(test)]
 let trace_ref=&trace;
 let token=match cancellation{Some(state)=>state.token(),None=>CancellationToken::empty()};
 let mut progress=new_planning_progress();let site=Site::InputPreparation;let observed=observe_at(token,site);
 match observed{Ok(())=>{},Err(note)=>{let error=finish_before_ledger(note,progress,#[cfg(test)] trace_ref);return Err(error);}}
 let progress_ref=&mut progress;let input_result=prepare_input::<K>(keys,cancellation,progress_ref);
 let input=match input_result{Ok(matched)=>matched,Err(note)=>{let error=finish_before_ledger(note,progress,#[cfg(test)] trace_ref);return Err(error);}};
 let(source,borrowed)=input;let source_ref=&source;let progress_ref=&mut progress;let planned=plan_entry(source_ref,borrowed,progress_ref);
 let plan=match planned{Ok(matched)=>matched,Err(note)=>{drop(source);let error=finish_before_ledger(note,progress,#[cfg(test)] trace_ref);return Err(error);}};
 let TreeEntryPlan{work,resources}=plan;let planned_dynamic_peak=resources.dynamic_peak;
 let requested=ResourceLedger::new(resources.borrowed,resources.control,resources.reserved,resources.limit);
 let ledger=match requested{Ok(matched)=>matched,Err(error)=>{
  drop(source);let note_site=Site::ResourceAdmission;let note_position=Position::NotApplicable;let note_trigger=Trigger::Unavailable;let note_request=NumberFact::NotApplicable;let note_missing_index=MissingFact::NotApplicable;
  let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);
  let error=finish_before_ledger(note,progress,#[cfg(test)] trace_ref);return Err(error);
 }};
 let source_ref=&source;let ledger_ref=&ledger;let prepared_result=prepare_for_entry(source_ref,work,ledger_ref,token);
 drop(source);
 let prepared=match prepared_result{Ok(matched)=>matched,Err(note)=>{let input=progress.input;let error=finish_after_ledger(note,input,planned_dynamic_peak,ledger_ref,#[cfg(test)] trace_ref);return Err(error);}};
 let finished=finish_prepared(prepared,token);
 match finished{Ok(result)=>Ok(result),Err(note)=>{let input=progress.input;let error=finish_after_ledger(note,input,planned_dynamic_peak,ledger_ref,#[cfg(test)] trace_ref);Err(error)}}
}
