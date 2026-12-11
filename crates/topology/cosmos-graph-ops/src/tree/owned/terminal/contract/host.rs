use core::cell::Cell;
use cosmos_foundation::{CancellationState,Error,Result};
use cosmos_runtime::{ResourceLedger,PendingCharge};
use super::{kinds::StageKind,types::StageObservation,plan::stage_plan,worker::stage_worker};
use super::super::{observation::{Trace,Phase,Expected,finish},terminate::finish_after_ledger};
/// 失败worker结束owner后才造防御Pending；真实终止只调用一次，夹具随后撤销P。
/// O(n)/O(1)，计划E/D完整，Pending仅逻辑预留，不伪称物理D或正常公开残留。
pub(super) fn stage_host<K>(keys:&[u64],state:&CancellationState,kind:StageKind)->Result<StageObservation>{
 let _cover:u64=const{super::cost::require_stage_cover::<K>()};
 let shortfall=match kind{StageKind::Budget|StageKind::BudgetPending=>1,_=>0};
 let planned=stage_plan::<K>(keys,state,shortfall);let plan=match planned{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let(source,work,resources,shape)=plan;
 let borrowed=resources.borrowed;let control=resources.control;let dynamic=resources.dynamic_peak;let reserved=resources.reserved;let limit=resources.limit;
 let requested=ResourceLedger::new(borrowed,control,reserved,limit);
 let ledger=match requested{Ok(matched)=>matched,Err(error)=>{drop(source);return Err(error)}};let ledger_ref=&ledger;
 let worked=stage_worker(source,work,ledger_ref,state,kind);
 let note=match worked{Ok(note)=>note,Err(error)=>{let selected=seal_setup_failure(ledger_ref,error);return Err(selected);}};
 let with_pending=match kind{StageKind::PreparedPending|StageKind::BudgetPending=>true,_=>false};
 let request=1;let mut pending:Option<PendingCharge<'_>>=None;
 if with_pending{let locked=ledger.lock(request);match locked{Ok(matched)=>pending=Some(matched),Err(error)=>{let selected=seal_setup_failure(ledger_ref,error);return Err(selected);}}}
 let trace:Cell<Trace>=const{Cell::new(Trace{phase:Phase::Armed,..Trace::disabled()})};let trace_ref=&trace;
 let before=ledger.snapshot();let returned=finish_after_ledger(note,shape,dynamic,ledger_ref,trace_ref);
 let expected=Expected::OneReport;let record=finish(trace_ref,expected);let after=ledger.snapshot();
 let teardown_seal=match pending{Some(recovered)=>{recovered.cancel();ledger.seal()},None=>Ok(())};
 let final_snapshot=ledger.snapshot();let observation=StageObservation{returned,before,after,final_snapshot,teardown_seal,trace:record};Ok(observation)
}
/// 前件为owner均结束；真实seal错误优先，无申请，O(1)。
pub(super) fn seal_setup_failure(ledger:&ResourceLedger,original:Error)->Error{let sealed=ledger.seal();match sealed{Ok(())=>original,Err(error)=>error}}
