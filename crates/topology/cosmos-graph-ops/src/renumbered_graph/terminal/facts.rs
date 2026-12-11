//! 终止层只将已取得值组装为有限自持事实；账前和账后资源分类互斥。
use cosmos_foundation::Error;
use cosmos_runtime::{LedgerSnapshot,LedgerState};
use cosmos_diagnostics::{Module,Site,Position,Trigger,Input,NumberFact,MissingFact,ErrorFacts,TerminalFailureFacts,Resource,Operation,Publication,Cleanup,LedgerStateFact,SnapshotMoment};
use super::planning_types::PlanningProgress;
use super::super::{observed::{FailureSlot,ObservedGraphFailure},observed_input::number_fact};

/// 缺失上下文逐字段Unavailable，不制造新Error或覆盖原错；O(1)，无借用/owner。
pub(super) fn normalize_observed(observed:FailureSlot)->ObservedGraphFailure{match observed{Some(matched)=>matched,None=>{
 let module=Module::Unavailable;let site=Site::Unavailable;let position=Position::Unavailable;let trigger=Trigger::Unavailable;let input=Input::Unavailable;let current_request=NumberFact::Unavailable;ObservedGraphFailure{module,site,position,trigger,input,current_request}
}}}
pub(super) fn error_facts(error:Error)->ErrorFacts{let stage_if_absent=MissingFact::Unavailable;let index_if_absent=MissingFact::Unavailable;ErrorFacts{error,stage_if_absent,index_if_absent}}

/// 尚无ledger：只报告完整已得计划，不出现状态/U/P/H快照；O(1)，无申请。
pub(super) fn before_ledger_facts(error:Error,observed:FailureSlot,progress:&PlanningProgress)->TerminalFailureFacts{
 let note=normalize_observed(observed);let ObservedGraphFailure{module,site,position,trigger,input,current_request:_current_request}=note;
 let original=error_facts(error);let borrowed_argument=progress.borrowed;let control_argument=progress.control;let dynamic_argument=progress.dynamic_peak;let reserved_argument=progress.limit;let limit_argument=progress.limit;
 let borrowed=number_fact(borrowed_argument);let control=number_fact(control_argument);let dynamic_peak=number_fact(dynamic_argument);let reserved=number_fact(reserved_argument);let limit=number_fact(limit_argument);
 let resource=Resource::WorkingSetPlan{borrowed,control,dynamic_peak,reserved,limit};let operation=Operation::GraphRenumbering;let publication=Publication::NotPublished;let cleanup=Cleanup::NoStorageAcquired;
 TerminalFailureFacts{original,operation,module,site,position,trigger,input,resource,publication,cleanup}
}
/// 前件为owner实际回收已结束；只读取传入真实snapshot，不从U-E反推物理D。
/// 原业务位置保持，seal错误只在cleanup中；O(1)，无申请/额外扫描或共享写。
pub(super) fn after_ledger_facts(business_error:Error,observed:FailureSlot,snapshot:LedgerSnapshot,dynamic_peak:u64,cleanup:Cleanup)->TerminalFailureFacts{
 let note=normalize_observed(observed);let ObservedGraphFailure{module,site,position,trigger,input,current_request}=note;let original=error_facts(business_error);
 let actual_state=snapshot.state;let state=match actual_state{LedgerState::Open=>LedgerStateFact::Open,LedgerState::Sealed=>LedgerStateFact::Sealed,LedgerState::ClosedWithResult=>LedgerStateFact::ClosedWithResult};
 let moment=SnapshotMoment::AfterCleanup;let planned_dynamic_peak=NumberFact::Known(dynamic_peak);
 let resource=Resource::ObservedWithPlan{state,moment,borrowed:snapshot.borrowed,control:snapshot.exit,used:snapshot.used,pending:snapshot.pending,reserved:snapshot.reserved,high_water:snapshot.high_water,limit:snapshot.limit,current_request,planned_dynamic_peak};
 let operation=Operation::GraphRenumbering;let publication=Publication::NotPublished;TerminalFailureFacts{original,operation,module,site,position,trigger,input,resource,publication,cleanup}
}
