//! Pending一旦成立，任何返回都先显式cancel；真实F19负责Prepared完整回收。
use core::cell::Cell;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_runtime::ResourceLedger;
use super::{prepare::prepare_empty,types::GreenWork};
use super::super::trace::Trace;
use super::super::super::raw::RawGraphInputs;
/// 固定空图阶段；physical_dynamic_peak是D，不是含Pending的T。O(1)，无替代report。
pub(super) fn green_worker(vertex_offsets:&[u64],edge_offsets:&[u64],ledger:&ResourceLedger,state:&CancellationState,token:CancellationToken<'_>,physical_dynamic_peak:u64,with_pending:bool,trace:&Cell<Trace>)->Result<GreenWork>{
 let prepared_result=prepare_empty(vertex_offsets,edge_offsets,ledger,token);let prepared=match prepared_result{Ok(matched)=>matched,Err(error)=>return Err(error)};let ready=ledger.snapshot();
 let mut pending=None;
 if with_pending{let locked=ledger.lock(1);let receipt=match locked{Ok(matched)=>matched,Err(error)=>{let _dropped_prepare_on_lock_error=drop(prepared);return Err(error);}};let assigned_pending=Some(receipt);pending=assigned_pending;}
 let empty64:&[u64]=&[];let empty8:&[u8]=&[];
 let raw=RawGraphInputs{n:0,r:7,sources:empty64,targets:empty64,p_v:empty64,p_e:empty64,vertex_full:empty64,vertex_present:empty8,vertex_partial:empty64,edge_full:empty64,edge_present:empty8,edge_partial:empty64,vertex_origin_offsets:vertex_offsets,vertex_origin_targets:empty64,edge_origin_offsets:edge_offsets,edge_origin_targets:empty64,edge_vertex_targets:empty64,vertex_edge_present:empty8,vertex_edge_targets:empty64};let raw_ref=&raw;let trace_argument=Some(trace);
 let _requested=state.request_cancel();let finished=super::super::super::finish::finish_prepared(prepared,raw_ref,ledger,token,physical_dynamic_peak,trace_argument);let terminal=ledger.snapshot();
 match pending{Some(pending_receipt)=>{let _cancelled_pending=pending_receipt.cancel();},None=>{}}
 let selected=match finished{Err(matched_error)=>matched_error,Ok(unexpected)=>{let _dropped_unexpected=drop(unexpected);let unexpected_code=ErrorCode::InternalInvariantViolation;let unexpected_error=Error::new(unexpected_code);return Err(unexpected_error);}};
 let assembled=GreenWork{selected,ready,terminal};Ok(assembled)
}
