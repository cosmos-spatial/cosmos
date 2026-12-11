//! 每次调用自持的非Copy单槽观察；移动真实Facts/Outcome，不替换真实report。
use core::cell::Cell;
use cosmos_diagnostics::{TerminalFailureFacts,ReportOutcome};
#[path="trace_phase.rs"] mod phase;
#[path="trace_count.rs"] mod count;
#[path="trace_expected.rs"] mod expected;
pub(super) use phase::Phase;
pub(super) use count::Count;
pub(super) use expected::Expected;
pub(in crate::renumbered_graph::terminal) struct ReportCapture{pub facts:TerminalFailureFacts,pub outcome:ReportOutcome}
pub(in crate::renumbered_graph::terminal) struct Trace{pub phase:Phase,pub begins:Count,pub ends:Count,pub reset_fault:bool,pub reentry_fault:bool,pub duplicate_fault:bool,pub unpaired_fault:bool,pub finish_fault:bool,pub record:Option<ReportCapture>}
impl Trace{pub(super) const fn disabled()->Self{Self{phase:Phase::Disabled,begins:Count::Zero,ends:Count::Zero,reset_fault:false,reentry_fault:false,duplicate_fault:false,unpaired_fault:false,finish_fault:false,record:None}}}
pub(super) fn advance(count:Count)->Count{match count{Count::Zero=>Count::One,Count::One|Count::Many=>Count::Many}}
/// 只更新局部观察；重复不阻止业务报告，O(1)，无申请/共享/回调。
pub(in crate::renumbered_graph::terminal) fn observe_before(cell:&Cell<Trace>){
 let blank=const{Trace::disabled()};let mut state=cell.replace(blank);let phase=state.phase;let enabled=match phase{Phase::Disabled=>false,_=>true};
 if enabled{let old_count=state.begins;let new_count=advance(old_count);state.begins=new_count;let mut flag=false;let next_phase=match phase{Phase::Armed=>Phase::InReport,Phase::InReport=>{flag=true;state.reentry_fault=flag;Phase::InReport},Phase::Complete=>{flag=true;state.duplicate_fault=flag;Phase::Complete},Phase::Disabled=>Phase::Disabled};state.phase=next_phase;}
 let _displaced=cell.replace(state);
}
/// 只移动同次真实报告的Facts/Outcome，重复保留首条完整记录；O(1)，无申请。
pub(in crate::renumbered_graph::terminal) fn observe_after(cell:&Cell<Trace>,facts:TerminalFailureFacts,outcome:ReportOutcome){
 let incoming=ReportCapture{facts,outcome};let blank=const{Trace::disabled()};let mut state=cell.replace(blank);let phase=state.phase;let enabled=match phase{Phase::Disabled=>false,_=>true};let record_ref=&state.record;let vacant=match record_ref{None=>true,Some(_stored)=>false};let acceptable=match phase{Phase::InReport=>vacant,_=>false};
 if enabled{let old_count=state.ends;let new_count=advance(old_count);state.ends=new_count;}if acceptable{let recorded=Some(incoming);state.record=recorded;}
 let mut flag=false;let next_phase=match phase{Phase::Disabled=>Phase::Disabled,Phase::InReport=>Phase::Complete,Phase::Armed=>{flag=true;state.unpaired_fault=flag;Phase::Armed},Phase::Complete=>{flag=true;state.duplicate_fault=flag;Phase::Complete}};state.phase=next_phase;let _displaced=cell.replace(state);
}
/// 仅Disabled可正常Armed，返回完整旧Trace；O(1)，无申请/跨调用状态。
pub(super) fn reset(cell:&Cell<Trace>)->Trace{
 let blank=const{Trace::disabled()};let previous=cell.replace(blank);let previous_ref=&previous;let phase=previous_ref.phase;let clean=match phase{Phase::Disabled=>true,_=>false};let invalid=!clean;let mut armed=const{Trace{phase:Phase::Armed,..Trace::disabled()}};armed.reset_fault=invalid;let _displaced=cell.replace(armed);previous
}
/// 取出完整记录并复位Disabled；协议故障不覆盖业务Error，O(1)，无申请。
pub(super) fn finish(cell:&Cell<Trace>,expected:Expected)->Trace{
 let blank=const{Trace::disabled()};let mut state=cell.replace(blank);let phase=state.phase;let good=match expected{Expected::ZeroReports=>match phase{Phase::Armed=>true,_=>false},Expected::OneReport=>match phase{Phase::Complete=>true,_=>false}};let flag=!good;if flag{state.finish_fault=true;}state
}

/// 普通测试层形成两份可区分事实；两次都调用真实report，观察不能抑制它。
#[test]
fn local_capture_moves_real_facts_and_outcome_once(){
 use cosmos_foundation::{Error,ErrorCode};use cosmos_diagnostics::*;
 fn facts(index:Option<u64>)->TerminalFailureFacts{TerminalFailureFacts{original:ErrorFacts{error:Error{code:ErrorCode::Cancelled,stage:None,input_index:index},stage_if_absent:MissingFact::Unavailable,index_if_absent:MissingFact::Unavailable},operation:Operation::GraphRenumbering,module:Module::GraphOps,site:Site::Commit,position:Position::Unavailable,trigger:Trigger::Unavailable,input:Input::Unavailable,resource:Resource::Unavailable,publication:Publication::NotPublished,cleanup:Cleanup::Completed}}
 let cell=const{Cell::new(Trace::disabled())};drop(reset(&cell));let first=facts(None);observe_before(&cell);let first_outcome=cosmos_diagnostics::report_terminal_failure(&first);observe_after(&cell,first,first_outcome);
 let second=facts(Some(7));observe_before(&cell);let second_outcome=cosmos_diagnostics::report_terminal_failure(&second);observe_after(&cell,second,second_outcome);
 let trace=finish(&cell,Expected::OneReport);assert_eq!(trace.begins,Count::Many);assert_eq!(trace.ends,Count::Many);assert!(trace.duplicate_fault);let record=trace.record.expect("必须保留首条完整捕获");assert_eq!(record.facts,facts(None));assert_eq!(record.outcome,ReportOutcome::SuppressedCancellation);
 let second_finish=finish(&cell,Expected::OneReport);assert!(second_finish.finish_fault);
 drop(reset(&cell));drop(reset(&cell));let armed_reset=finish(&cell,Expected::ZeroReports);assert!(armed_reset.reset_fault);
 drop(reset(&cell));let first=facts(None);observe_before(&cell);observe_before(&cell);let outcome=cosmos_diagnostics::report_terminal_failure(&first);observe_after(&cell,first,outcome);let reentry=finish(&cell,Expected::OneReport);assert!(reentry.reentry_fault);assert_eq!(reentry.record.expect("重入仍保留首条真实捕获").facts,facts(None));
}
