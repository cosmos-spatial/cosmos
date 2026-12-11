use cosmos_foundation::{CancellationState,Error,ErrorCode};
use cosmos_diagnostics::{Cleanup,Resource,NumberFact,Input,LedgerStateFact,SnapshotMoment,ReportOutcome};
use cosmos_runtime::LedgerState;
use super::{kinds::StageKind,host::stage_host,before_ledger::before_host};
use super::super::observation::{Trace,Count,Phase};
fn single(trace:&Trace){assert!(matches!(trace.phase,Phase::Complete));assert!(matches!(trace.begins,Count::One));assert!(matches!(trace.ends,Count::One));assert!(!trace.faults.reset&&!trace.faults.reentry&&!trace.faults.duplicate&&!trace.faults.unpaired&&!trace.faults.finish);assert!(trace.record.is_some());}
#[test]
fn four_real_terminal_stages_preserve_error_cleanup_and_single_report(){
 for kind in [StageKind::PreparedCancel,StageKind::Budget,StageKind::PreparedPending,StageKind::BudgetPending]{
  let state=CancellationState::new();let observed=stage_host::<()>(&[11,29,11],&state,kind).unwrap();single(&observed.trace);
  let pending=matches!(kind,StageKind::PreparedPending|StageKind::BudgetPending);let budget=matches!(kind,StageKind::Budget|StageKind::BudgetPending);
  let original=Error::new(if budget{ErrorCode::BudgetExceeded}else{ErrorCode::Cancelled});
  assert_eq!(observed.returned,if pending{Error::new(ErrorCode::InternalInvariantViolation)}else{original});
  assert_eq!(observed.before.used,observed.before.exit);assert_eq!(observed.before.pending,if pending{1}else{0});
  assert_eq!(observed.after.state,if pending{LedgerState::Open}else{LedgerState::Sealed});assert_eq!(observed.after.pending,if pending{1}else{0});
  assert_eq!(observed.final_snapshot.state,LedgerState::Sealed);assert_eq!(observed.final_snapshot.used,observed.final_snapshot.exit);assert_eq!(observed.final_snapshot.pending,0);assert_eq!(observed.teardown_seal,Ok(()));
  let record=observed.trace.record.unwrap();assert_eq!(record.facts.original.error,original);
  assert_eq!(record.facts.input,Input::SourceTree{source_occurrences:NumberFact::Known(3),nodes:NumberFact::Known(5),parents_len:NumberFact::Known(4),bitmap_bytes:NumberFact::Known(1)});
  if pending{assert!(matches!(record.facts.cleanup,Cleanup::ErrorReturned(ref e)if e.error.code==ErrorCode::InternalInvariantViolation));}else{assert_eq!(record.facts.cleanup,Cleanup::Completed);}
  match record.facts.resource{Resource::ObservedWithPlan{state,moment,borrowed,control,used,pending:actual_pending,reserved,high_water,limit,planned_dynamic_peak,..}=>{
   assert_eq!(state,if pending{LedgerStateFact::Open}else{LedgerStateFact::Sealed});assert_eq!(moment,SnapshotMoment::AfterCleanup);
   assert_eq!((borrowed,control,used,actual_pending,reserved,high_water,limit),(observed.after.borrowed,observed.after.exit,observed.after.used,observed.after.pending,observed.after.reserved,observed.after.high_water,observed.after.limit));
   assert_eq!(planned_dynamic_peak,NumberFact::Known(192));},_=>panic!("必须观察同次真实快照")}
  if !budget&&!pending{assert_eq!(record.outcome,ReportOutcome::SuppressedCancellation);}else{assert!(matches!(record.outcome,ReportOutcome::BackendFinished{..}));}
 }
}
#[test]
fn real_partial_before_ledger_keeps_unknown_plan(){
 let state=CancellationState::new();let(error,trace)=before_host::<()>(&[11,29,11],&state).unwrap();single(&trace);assert_eq!(error.code,ErrorCode::Cancelled);
 let record=trace.record.unwrap();assert_eq!(record.outcome,ReportOutcome::SuppressedCancellation);assert_eq!(record.facts.cleanup,Cleanup::NoStorageAcquired);
 assert_eq!(record.facts.input,Input::SourceTree{source_occurrences:NumberFact::Known(3),nodes:NumberFact::Unavailable,parents_len:NumberFact::Unavailable,bitmap_bytes:NumberFact::Unavailable});
 assert_eq!(record.facts.resource,Resource::WorkingSetPlan{borrowed:NumberFact::Known(25),control:NumberFact::Unavailable,dynamic_peak:NumberFact::Unavailable,reserved:NumberFact::Unavailable,limit:NumberFact::Unavailable});
}
