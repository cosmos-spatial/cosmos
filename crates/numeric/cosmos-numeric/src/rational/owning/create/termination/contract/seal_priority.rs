//! 同一RED叶名迁入真实P20/P26；四格仅核当前入口的优先级。
use cosmos_foundation::{Error,ErrorCode};
use cosmos_runtime::{ResourceLedger,LedgerState,resource_entry_control_cost};
use cosmos_diagnostics::{Module,Site,Position,Trigger,LedgerStateFact,SnapshotMoment,ReportOutcome};
use crate::rational::owning::create::{contract::{input_facts,planning_facts},types::RationalCreationFailure,
    observation::{Guard,Clean,Resources,Number}};

#[test]
fn ni_cp0_02_cancel_cannot_hide_real_pending() {
    let noncancel=match ResourceLedger::new(0,1,0,0){Err(error)=>error,Ok(_)=>panic!("真实预算拒绝正控制失效")};
    assert_eq!(noncancel,Error::new(ErrorCode::BudgetExceeded));let e=resource_entry_control_cost::<u32>().unwrap();let r=e.checked_add(1).unwrap();
    for original in [noncancel,Error::new(ErrorCode::Cancelled)] {for retain in [false,true] {
        let ledger=ResourceLedger::new(0,e,r,r).unwrap();let pending=if retain {Some(ledger.lock(1).unwrap())} else {None};
        let input=input_facts();let planning=planning_facts();let guard=Guard::arm();
        let failure=RationalCreationFailure {error:original,module:Module::Numeric,site:Site::Commit,position:Position::NotApplicable,trigger:Trigger::Unavailable};
        let returned=super::super::terminate_after_cleanup(failure,&input,&planning,&ledger);let snapshot=ledger.snapshot();
        let cleanup=match pending {Some(pending)=>{pending.cancel();Some(ledger.seal())},None=>None};
        let record=guard.finish();assert_eq!(record.original.error,original);
        assert_eq!(record.original.stage,cosmos_diagnostics::MissingFact::Unavailable);assert_eq!(record.original.index,cosmos_diagnostics::MissingFact::NotApplicable);
        if retain {let actual=Error::new(ErrorCode::InternalInvariantViolation);assert_eq!(returned,actual);assert_eq!(snapshot.state,LedgerState::Open);assert_eq!(snapshot.pending,1);
            assert_eq!(cleanup,Some(Ok(())));assert!(matches!(record.cleanup,Clean::Error(value) if value.error==actual));
            assert_ne!(record.outcome,Some(ReportOutcome::SuppressedCancellation));
        } else {assert_eq!(returned,original);assert_eq!(snapshot.state,LedgerState::Sealed);assert_eq!(snapshot.pending,0);assert_eq!(record.cleanup,Clean::Completed);
            if original.code==ErrorCode::Cancelled {assert_eq!(record.outcome,Some(ReportOutcome::SuppressedCancellation));}}
        assert_eq!(snapshot.used,e);assert_eq!(snapshot.high_water,if retain {r}else{e});
        assert_eq!(record.resource,Resources::Observed {state:if retain {LedgerStateFact::Open}else{LedgerStateFact::Sealed},moment:SnapshotMoment::AfterCleanup,
            book:[0,e,e,if retain {1}else{0},r,if retain {r}else{e},r],request:Number::NotApplicable,planned:Number::Unavailable});
    }}
}
