use core::cell::Cell;
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result};
use cosmos_diagnostics::Site;
use super::types::BeforeObservation;
use super::super::{types::new_planning_progress,input::prepare_input,super::failure::observe_at,terminate::finish_before_ledger,observation::{Trace,Phase,Expected,finish}};
/// 真实取得n/B后取消的私有接缝，不冒充公共故障注入；无ledger/owner。
/// O(1)，先结束Source再真实报告一次，未取得E/R/L保持未知。
pub(super) fn before_host<K>(keys:&[u64],state:&CancellationState)->Result<BeforeObservation>{
 let _cover:u64=const{super::cost::require_stage_cover::<K>()};let mut progress=new_planning_progress();let cancellation=Some(state);let progress_ref=&mut progress;
 let prepared=prepare_input::<K>(keys,cancellation,progress_ref);let input=match prepared{Ok(matched)=>matched,Err(note)=>{let error=note.original.error;return Err(error);}};
 let(source,_borrowed)=input;let token=state.token();state.request_cancel();let site=Site::InputPreparation;let observed=observe_at(token,site);drop(source);
 match observed{Ok(())=>{let code=ErrorCode::InternalInvariantViolation;let error=Error::new(code);Err(error)},Err(note)=>{
 let trace:Cell<Trace>=const{Cell::new(Trace{phase:Phase::Armed,..Trace::disabled()})};let trace_ref=&trace;
 let returned=finish_before_ledger(note,progress,trace_ref);let expected=Expected::OneReport;let record=finish(trace_ref,expected);
 let assembled=(returned,record);Ok(assembled)
 }}
}
