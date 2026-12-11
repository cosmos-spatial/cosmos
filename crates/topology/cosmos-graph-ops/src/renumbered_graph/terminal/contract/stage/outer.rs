//! 真实绿色阶段的完整受控外层；测试断言在返回之后。
use core::cell::Cell;
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result};
use cosmos_runtime::ResourceLedger;
use super::{cost,planner::empty_stage_reserve_peak,settle::settle_stage,worker::green_worker,types::GreenEvidence};
use super::super::trace::{Trace,Expected,reset,finish};
/// 首句独立E0；D与T分别规划，worker无条件settle且始终取出同一Trace。
/// 本地数组/state/Cell归H，B=0；O(1)控制，无外部observer或测试故障入口。
pub(super) fn run_green_stage(with_pending:bool)->Result<GreenEvidence>{
 let _static_cover=const{cost::require_green_cover()};
 let quoted=cost::green_stage_control_cost();let exit=match quoted{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let planned_dynamic=empty_stage_reserve_peak(0);let dynamic=match planned_dynamic{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let extra=if with_pending{1}else{0};let planned_reserve=empty_stage_reserve_peak(extra);let reserve_peak=match planned_reserve{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let checked=exit.checked_add(reserve_peak);let limit=match checked{Some(matched)=>matched,None=>{let code=ErrorCode::RepresentationCapacityExceeded;let error=Error::new(code);return Err(error);}};
 let created=ResourceLedger::new(0,exit,limit,limit);let ledger=match created{Ok(matched)=>matched,Err(error)=>return Err(error)};let ledger_ref=&ledger;
 let vertex_offsets=[0_u64];let edge_offsets=[0_u64];let vertex_array_ref=&vertex_offsets;let edge_array_ref=&edge_offsets;let vertex_slice:&[u64]=vertex_array_ref;let edge_slice:&[u64]=edge_array_ref;
 let state=const{CancellationState::new()};let state_ref=&state;let token=state_ref.token();
 let cell=const{Cell::new(Trace::disabled())};let cell_ref=&cell;let old_trace=reset(cell_ref);let _dropped_old_trace=drop(old_trace);
 let worked=green_worker(vertex_slice,edge_slice,ledger_ref,state_ref,token,dynamic,with_pending,cell_ref);
 let settled=settle_stage(ledger_ref);let(settle_result,final_snapshot)=settled;let expected=Expected::OneReport;let trace=finish(cell_ref,expected);
 match settle_result{Ok(())=>{},Err(cleanup_error)=>return Err(cleanup_error)}
 let work=match worked{Ok(matched)=>matched,Err(error)=>return Err(error)};let assembled=GreenEvidence{work,final_snapshot,trace};Ok(assembled)
}
