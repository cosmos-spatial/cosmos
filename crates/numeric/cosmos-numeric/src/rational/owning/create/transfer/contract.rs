//! G04～G06：真实输入借用结束与两条完整恢复owner清理路径。
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode};
use cosmos_runtime::{ResourceLedger,LedgerState};
use crate::IntegerSign;
use super::super::{contract::{created,check,input_facts,planning_facts},preflight::prepare_creation_inputs,
    termination::terminate_after_cleanup,observation::{Guard,Clean,Resources}};

#[test]
fn source_borrows_end_before_prepared_return() {
    let mut n=[0;4];let mut d=[0;4];let mut input=input_facts();let mut planning=planning_facts();
    let (ni,di,b)=created(prepare_creation_inputs(6,15,&mut n,&mut d,None,CancellationToken::empty(),&mut input,&mut planning));
    let ledger=ResourceLedger::new(b.borrowed,b.control,b.reserved,b.limit).unwrap();
    let prepared=created(super::prepare_creation(ni,di,&ledger,CancellationToken::empty()));
    n.fill(0xdeadbeef);d.fill(0xbadf00d);assert_eq!(n,[0xdeadbeef;4]);assert_eq!(d,[0xbadf00d;4]);
    let value=created(super::publish_creation(prepared,CancellationToken::empty()));check(&value,IntegerSign::Positive,&[2],&[5]);
    assert_eq!(ledger.snapshot().state,LedgerState::ClosedWithResult);
}

#[test]
fn finish_cancel_restores_and_releases_owner() {
    let state=CancellationState::new();let mut n=[0;4];let mut d=[0;4];let mut input=input_facts();let mut planning=planning_facts();
    let (ni,di,b)=created(prepare_creation_inputs(6,15,&mut n,&mut d,Some(&state),state.token(),&mut input,&mut planning));
    let ledger=ResourceLedger::new(b.borrowed,b.control,b.reserved,b.limit).unwrap();
    let prepared=created(super::prepare_creation(ni,di,&ledger,state.token()));let allocated=ledger.snapshot();
    state.request_cancel();let failure=match super::publish_creation(prepared,state.token()){Err(f)=>f,Ok(_)=>panic!("最后取消未生效")};
    assert!(allocated.used>b.control);assert_eq!(failure.error,Error::new(ErrorCode::Cancelled));
    let freed=ledger.snapshot();assert_eq!((freed.used,freed.pending),(b.control,0));
    let guard=Guard::arm();let error=terminate_after_cleanup(failure,&input,&planning,&ledger);let record=guard.finish();
    assert_eq!(error,Error::new(ErrorCode::Cancelled));assert_eq!(record.cleanup,Clean::Completed);
    assert_eq!(record.outcome,Some(cosmos_diagnostics::ReportOutcome::SuppressedCancellation));assert_eq!(ledger.snapshot().state,LedgerState::Sealed);
}

#[test]
fn finish_pending_restores_before_termination() {
    let mut n=[0;4];let mut d=[0;4];let mut input=input_facts();let mut planning=planning_facts();
    let (ni,di,b)=created(prepare_creation_inputs(6,15,&mut n,&mut d,None,CancellationToken::empty(),&mut input,&mut planning));
    let ledger=ResourceLedger::new(b.borrowed,b.control,b.reserved.checked_add(1).unwrap(),b.limit.checked_add(1).unwrap()).unwrap();
    let prepared=created(super::prepare_creation(ni,di,&ledger,CancellationToken::empty()));let allocated=ledger.snapshot();
    let pending=ledger.lock(1).unwrap();let guard=Guard::arm();
    let selected=match super::publish_creation(prepared,CancellationToken::empty()) {
        Err(failure)=>Some(terminate_after_cleanup(failure,&input,&planning,&ledger)),Ok(value)=>{drop(value);None}
    };
    let observed=ledger.snapshot();pending.cancel();let sealed=ledger.seal();let cleaned=ledger.snapshot();
    assert_eq!(selected,Some(Error::new(ErrorCode::InternalInvariantViolation)));assert!(allocated.used>b.control);
    assert_eq!((observed.state,observed.used,observed.pending),(LedgerState::Open,b.control,1));
    assert_eq!(sealed,Ok(()));assert_eq!((cleaned.state,cleaned.used,cleaned.pending),(LedgerState::Sealed,b.control,0));
    let record=guard.finish();assert!(matches!(record.cleanup,Clean::Error(_)));
    assert!(matches!(record.resource,Resources::Observed {state:cosmos_diagnostics::LedgerStateFact::Open,book,..} if book[2]==b.control&&book[3]==1));
}
