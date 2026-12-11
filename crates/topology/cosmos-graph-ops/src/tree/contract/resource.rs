extern crate std;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode};
use cosmos_index::U64KeySource;
use super::super::{build_checked_source_tree,produce::produce,check::check_frozen};
use super::{driver::{self,Kind},host};

#[test]
fn exact_budget_and_first_second_allocation_shortfall() {
    let keys=[23,23];
    let (layout,x8)=driver::layouts(2);
    let d64=layout.allocation_layout().allocation_bytes();
    let d8=x8.allocation_bytes();
    let exact=host::tree_round_trip::<Kind>(&keys,0,CancellationToken::empty()).unwrap();
    assert_eq!(exact.0,Ok((3,2)));
    assert_eq!(exact.1.high_water,16+driver::control()+d64+d8);
    for (shortfall,acquired) in [(1,d64),(d8+1,0)] {
        let outcome=host::tree_round_trip::<Kind>(&keys,shortfall,CancellationToken::empty()).unwrap();
        assert_eq!(outcome.0,Err(Error::new(ErrorCode::BudgetExceeded)));
        driver::sealed(outcome.1);
        assert_eq!(outcome.1.high_water,16+driver::control()+acquired);
        assert_eq!(outcome.1.reserved,outcome.1.limit-shortfall);
        std::println!("缺额={shortfall} 实际已取得={acquired} snapshot={:?}",outcome.1);
    }
}

#[test]
fn real_producer_error_releases_acquired_nonempty_building() {
    let keys=[23,23];
    let source=U64KeySource::<Kind>::new(&keys).unwrap();
    let ledger=driver::ledger(&keys,&[],0);
    let (layout,_)=driver::layouts(2);
    let d64=layout.allocation_layout().allocation_bytes();
    let state=CancellationState::new();
    let token=state.token();
    assert!(!token.is_cancelled());
    state.request_cancel();
    // 直接进入真实produce：先取得B64，再由真实Producer入口返回Cancelled。
    let produced=produce(&source,layout,&ledger,token);
    assert!(matches!(produced,Err(error) if error==Error::new(ErrorCode::Cancelled)));
    driver::released(ledger.snapshot());
    assert_eq!(ledger.snapshot().high_water,16+driver::control()+d64);
    ledger.seal().unwrap();
    driver::sealed(ledger.snapshot());
}

#[test]
fn real_checker_error_returns_and_releases_original_frozen() {
    let keys=[23,23];
    let words=[1,0,0,2,0,0];
    let source=U64KeySource::<Kind>::new(&keys).unwrap();
    let ledger=driver::ledger(&keys,&words,0);
    let frozen=driver::frozen(&ledger,&words);
    let (_,x8)=driver::layouts(2);
    let checked=check_frozen(&source,frozen,x8,&ledger,CancellationToken::empty());
    assert!(matches!(checked,Err(error) if error==Error::new(ErrorCode::CandidateRejected)));
    driver::released(ledger.snapshot());
    assert_eq!(ledger.snapshot().high_water,ledger.snapshot().limit);
    ledger.seal().unwrap();
    driver::sealed(ledger.snapshot());
}

#[test]
fn both_real_entries_observe_initial_cancel_before_empty_or_budget() {
    let state=CancellationState::new();
    let token=state.token();
    state.request_cancel();
    let cancelled=Error::new(ErrorCode::Cancelled);
    for keys in [&[][..],&[23_u64][..]] {
        let source=U64KeySource::<Kind>::new(keys).unwrap();
        let full=driver::ledger(keys,&[],0);
        let before=full.snapshot();
        // 非空时R=B+E，真实不足D64；没有取消会在第一次申请处预算拒绝。
        let ledger=cosmos_runtime::ResourceLedger::new(before.borrowed,before.exit,
            before.borrowed+before.exit,before.limit).unwrap();
        let before=ledger.snapshot();
        let built=build_checked_source_tree(&source,&ledger,token);
        assert!(matches!(built,Err(error) if error==cancelled));
        assert_eq!(ledger.snapshot(),before);
        ledger.seal().unwrap();
        driver::sealed(ledger.snapshot());
    }
    assert_eq!(host::tree_round_trip::<Kind>(&[],0,token),Err(cancelled));
    let (layout,x8)=driver::layouts(1);
    let shortfall=layout.allocation_layout().allocation_bytes()+x8.allocation_bytes()+1;
    assert_eq!(host::tree_round_trip::<Kind>(&[23],shortfall,token),Err(cancelled));
    assert_eq!(host::tree_round_trip::<Kind>(&[23],shortfall,CancellationToken::empty()),
        Err(Error::new(ErrorCode::BudgetExceeded)));
    // 同一准备域的非取消控制，确认第一入口确实缺实际申请容量。
    let keys=[23];
    let source=U64KeySource::<Kind>::new(&keys).unwrap();
    let e=driver::control();
    let ledger=cosmos_runtime::ResourceLedger::new(8,e,8+e,8+e).unwrap();
    assert!(matches!(build_checked_source_tree(&source,&ledger,CancellationToken::empty()),
        Err(error) if error.code==ErrorCode::BudgetExceeded));
    driver::released(ledger.snapshot());
    ledger.seal().unwrap();
}
