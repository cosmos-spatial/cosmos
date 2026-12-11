extern crate std;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode};
use cosmos_index::U64KeySource;
use super::super::{build_checked_source_tree,produce::produce,check::check_frozen};
use super::{driver::{self,Kind},host,scan::scan_step};

#[test]
fn cancel_after_produce_releases_frozen_before_scratch() {
    let keys=[23,23];
    let source=U64KeySource::<Kind>::new(&keys).unwrap();
    let ledger=driver::ledger(&keys,&[],0);
    let (layout,x8)=driver::layouts(2);
    let state=CancellationState::new();let token=state.token();
    let frozen=produce(&source,layout,&ledger,token).unwrap();
    let before=ledger.snapshot();
    state.request_cancel();
    assert!(matches!(check_frozen(&source,frozen,x8,&ledger,token),Err(error) if error.code==ErrorCode::Cancelled));
    driver::released(ledger.snapshot());
    assert_eq!(ledger.snapshot().high_water,before.high_water);
    ledger.seal().unwrap();
}

#[test]
fn cancel_after_real_build_consumes_and_releases_checked() {
    let keys=[23,23];
    let source=U64KeySource::<Kind>::new(&keys).unwrap();
    let ledger=driver::ledger(&keys,&[],0);
    let state=CancellationState::new();let token=state.token();
    let checked=build_checked_source_tree(&source,&ledger,token).unwrap();
    state.request_cancel();
    assert_eq!(host::consume_checked(&source,&keys,checked,token),Err(Error::new(ErrorCode::Cancelled)));
    driver::released(ledger.snapshot());
    ledger.seal().unwrap();
}

#[test]
fn same_state_cancel_between_complete_scan_chunks_preserves_progress() {
    let keys=std::vec![23;129];
    let source=U64KeySource::<Kind>::new(&keys).unwrap();
    let ledger=driver::ledger(&keys,&[],0);
    let state=CancellationState::new();let token=state.token();
    let checked=build_checked_source_tree(&source,&ledger,token).unwrap();
    let count=checked.node_count().unwrap();
    let mut next=0;let mut leaves=0;
    assert_eq!(scan_step(&checked,&source,&keys,129,count,&mut next,&mut leaves,token),Ok(false));
    assert_eq!(next,256);
    let progress=(next,leaves);let before=ledger.snapshot();
    state.request_cancel();
    assert_eq!(scan_step(&checked,&source,&keys,129,count,&mut next,&mut leaves,token),Err(Error::new(ErrorCode::Cancelled)));
    assert_eq!((next,leaves),progress);assert_eq!(ledger.snapshot(),before);
    drop(checked);driver::released(ledger.snapshot());ledger.seal().unwrap();
}

#[test]
fn final_success_cancelled_but_prior_real_budget_failure_preserved() {
    let keys=[23,23];
    for shortfall in [0,1] {
        let source=U64KeySource::<Kind>::new(&keys).unwrap();
        let ledger=driver::ledger(&keys,&[],shortfall);
        let state=CancellationState::new();let token=state.token();
        let result=host::run(&source,&keys,&ledger,token);
        if shortfall==0 {assert_eq!(result,Ok((3,2)));}
        else {assert_eq!(result,Err(Error::new(ErrorCode::BudgetExceeded)));}
        drop(source);driver::released(ledger.snapshot());
        state.request_cancel();
        let outcome=host::finish(result,&ledger,token).unwrap();
        assert_eq!(outcome.0,Err(Error::new(if shortfall==0 {ErrorCode::Cancelled} else {ErrorCode::BudgetExceeded})));
        driver::sealed(outcome.1);
    }
}

#[test]
fn interleaved_source_consume_rejects_binding_and_releases_owner() {
    let keys=[23,23];
    let source=U64KeySource::<Kind>::new(&keys).unwrap();
    let foreign=U64KeySource::<Kind>::new(&keys).unwrap();
    let ledger=driver::ledger(&keys,&[],0);
    let checked=build_checked_source_tree(&source,&ledger,CancellationToken::empty()).unwrap();
    assert_eq!(host::consume_checked(&foreign,&keys,checked,CancellationToken::empty()),Err(Error::new(ErrorCode::ContractMismatch)));
    driver::released(ledger.snapshot());ledger.seal().unwrap();
}
