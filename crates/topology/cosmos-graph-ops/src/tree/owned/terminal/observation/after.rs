use core::cell::Cell;
use cosmos_diagnostics::{TerminalFailureFacts,ReportOutcome};
use super::{Trace,Phase,ReportCapture,before::advance};
/// 真实report返回后移动原Facts/Outcome；仅InReport空槽可接收，不覆盖首条。
/// O(1)，无资源析构/申请/回调；Cell只属于当前测试调用。
pub(in crate::tree::owned::terminal) fn observe_after(cell:&Cell<Trace>,facts:TerminalFailureFacts,outcome:ReportOutcome){
 let incoming=ReportCapture{facts,outcome};let blank=const{Trace::disabled()};let mut state=cell.replace(blank);let phase=state.phase;
 let enabled=match phase{Phase::Disabled=>false,_=>true};let record_ref=&state.record;
 let vacant=match record_ref{None=>true,Some(_stored)=>false};
 let acceptable=match phase{Phase::InReport=>vacant,_=>false};
 if enabled{let old_count=state.ends;let new_count=advance(old_count);state.ends=new_count;}
 if acceptable{let recorded=Some(incoming);state.record=recorded;}
 let mut flag=false;let next_phase=match phase{Phase::Disabled=>Phase::Disabled,Phase::InReport=>Phase::Complete,Phase::Armed=>{flag=true;state.faults.unpaired=flag;Phase::Armed},Phase::Complete=>{flag=true;state.faults.duplicate=flag;Phase::Complete}};
 state.phase=next_phase;let _displaced=cell.replace(state);
}
