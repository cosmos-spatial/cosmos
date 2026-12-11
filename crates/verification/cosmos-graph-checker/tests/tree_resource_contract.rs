mod tree_support;
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{LedgerState, ResourceLedger};
use tree_support::{Kind,driver,cost,host};

#[test]
fn real_two_owner_peaks_rejections_and_all_cleanup_paths_seal() {
    let keys=[4,4]; let good=[1,0,1,2,0,0]; let bad=[1,0,0,2,0,0];
    let b=64; let e=driver::control(); let d64=48; let d8=1;
    for (words,shortfall,error,peak) in [(&good,0,None,b+e+d64+d8),
        (&bad,0,Some(ErrorCode::CandidateRejected),b+e+d64+d8),
        (&good,1,Some(ErrorCode::BudgetExceeded),b+e+d64),
        (&good,d8+1,Some(ErrorCode::BudgetExceeded),b+e)] {
        let (result,s)=host::checker_round_trip::<Kind>(&keys,words,shortfall,CancellationToken::empty()).unwrap();
        assert_eq!(result.map_err(|x|x.code),error.map_or(Ok(()),Err));
        assert_eq!(s.state,LedgerState::Sealed); assert_eq!(s.borrowed,b);
        assert_eq!(s.exit,e); assert_eq!(s.used,e); assert_eq!(s.pending,0);
        assert_eq!(s.high_water,peak); assert_eq!(s.limit,b+e+d64+d8);
        assert_eq!(s.reserved,s.limit-shortfall);
        assert!(s.borrowed+s.used+s.pending<=s.high_water && s.high_water<=s.reserved);
    }
}

#[test]
fn helper_same_state_entry_cancel_prevents_allocations_outer_has_no_ledger() {
    let keys=[7,7];let words=[1,0,1,2,0,0]; let b=64; let e=driver::control();
    let ledger=ResourceLedger::new(b,e,b+e+49,b+e+49).unwrap();
    let state=CancellationState::new();state.request_cancel();
    assert_eq!(host::run::<Kind>(&keys,&words,BufferLayout::for_capacity(6).unwrap(),BufferLayout::for_capacity(1).unwrap(),&ledger,state.token()),Err(Error::new(ErrorCode::Cancelled)));
    ledger.seal().unwrap();let s=ledger.snapshot();
    assert_eq!(s.used,e);assert_eq!(s.pending,0);assert_eq!(s.high_water,b+e);
    assert_eq!(host::checker_round_trip::<Kind>(&keys,&words,0,state.token()),Err(Error::new(ErrorCode::Cancelled)));
    assert!(cost::parent::<Kind>().unwrap()>0);
}
