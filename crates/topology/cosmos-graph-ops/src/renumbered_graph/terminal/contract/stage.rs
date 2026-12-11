//! 唯一RED同夹具迁入真实F19；局部Trace与原始日志承担不同证据。
extern crate std;
pub(super) mod types;
pub(super) mod planner;
mod prepare;
mod settle;
mod worker;
mod outer;
pub(super) mod cost;
use cosmos_foundation::{Error,ErrorCode};
use cosmos_runtime::LedgerState;
use cosmos_diagnostics::{Cleanup,Resource,NumberFact,LedgerStateFact,SnapshotMoment,ReportOutcome,StderrOutcome,Site};
use super::trace::{Count,Phase};

fn check(with_pending:bool){
 let evidence=match outer::run_green_stage(with_pending){Ok(value)=>value,Err(error)=>panic!("GRAPH_TERMINAL_SETUP_GREEN: {error:?}")};
 let ready=evidence.work.ready;let terminal=evidence.work.terminal;let final_snapshot=evidence.final_snapshot;
 assert_eq!(ready.state,LedgerState::Open);assert_eq!(ready.pending,0);assert!(ready.used>ready.exit);assert_eq!(ready.borrowed,0);
 assert_eq!(final_snapshot.state,LedgerState::Sealed);assert_eq!(final_snapshot.used,final_snapshot.exit);assert_eq!(final_snapshot.pending,0);
 assert_eq!((final_snapshot.borrowed,final_snapshot.exit,final_snapshot.reserved,final_snapshot.limit),(ready.borrowed,ready.exit,ready.reserved,ready.limit));
 let physical=planner::empty_stage_reserve_peak(0).unwrap();let reserved_peak=planner::empty_stage_reserve_peak(if with_pending{1}else{0}).unwrap();assert_eq!(ready.high_water,ready.exit+physical);assert_eq!(final_snapshot.high_water,ready.exit+reserved_peak);
 assert_eq!(evidence.work.selected,Error::new(if with_pending{ErrorCode::InternalInvariantViolation}else{ErrorCode::Cancelled}));
 let trace=evidence.trace;assert_eq!(trace.phase,Phase::Complete);assert_eq!(trace.begins,Count::One);assert_eq!(trace.ends,Count::One);assert!(!trace.reset_fault&&!trace.reentry_fault&&!trace.duplicate_fault&&!trace.unpaired_fault&&!trace.finish_fault);
 let capture=trace.record.expect("真实报告捕获");assert_eq!(capture.facts.original.error,Error::new(ErrorCode::Cancelled));assert_eq!(capture.facts.site,Site::Commit);
 let dynamic=planner::empty_stage_reserve_peak(0).unwrap();
 match capture.facts.resource{Resource::ObservedWithPlan{state,moment,borrowed,control,used,pending,reserved,high_water,limit,current_request,planned_dynamic_peak}=>{
  assert_eq!(moment,SnapshotMoment::AfterCleanup);assert_eq!((borrowed,control,used,pending,reserved,high_water,limit),(terminal.borrowed,terminal.exit,terminal.used,terminal.pending,terminal.reserved,terminal.high_water,terminal.limit));assert_eq!(current_request,NumberFact::Unavailable);assert_eq!(planned_dynamic_peak,NumberFact::Known(dynamic));
  assert_eq!(state,if with_pending{LedgerStateFact::Open}else{LedgerStateFact::Sealed});
 },_=>panic!("必须捕获真实账后计划快照")}
 assert_eq!(terminal.used,terminal.exit);assert_eq!(terminal.pending,if with_pending{1}else{0});
 if with_pending{match capture.facts.cleanup{Cleanup::ErrorReturned(error)=>assert_eq!(error.error,Error::new(ErrorCode::InternalInvariantViolation)),_=>panic!("必须保留真实seal错误")};assert!(matches!(capture.outcome,ReportOutcome::BackendFinished{outcome:StderrOutcome::WrittenAndFlushed,..}));}
 else{assert_eq!(capture.facts.cleanup,Cleanup::Completed);assert_eq!(capture.outcome,ReportOutcome::SuppressedCancellation);assert_eq!(terminal,final_snapshot);}
 std::println!("GRAPH_TERMINAL_STAGE pending={} ready={:?} terminal={:?} final={:?}",with_pending,ready,terminal,final_snapshot);
}
#[test]
fn cleanup_precedes_seal_after_real_finish_cancel(){check(false)}
#[test]
fn pending_seal_failure_preserves_cancelled_and_reports_once(){check(true)}
