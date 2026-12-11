extern crate std;
use cosmos_foundation::{CancellationState, Error, ErrorCode, CancellationToken as T};
use cosmos_runtime::{ResourceLedger, LedgerState};
use super::{host::{endpoint_round_trip,borrowed_bytes,workspace_plan,run,finish},host_cost::host_control_cost};

#[test]
fn three_owners_bitmap_big_small_and_small_big_keep_complete_capacity() {
    for (n,m) in [(9,1),(1,9)] {
        let os=std::vec![0;m]; let ot=std::vec![0;m]; let ns=std::vec![0;m]; let nt=std::vec![0;m];
        let pv: std::vec::Vec<u64>=(0..n).collect(); let pe: std::vec::Vec<u64>=(0..m as u64).collect();
        let state=CancellationState::new();
        let (result,snap)=endpoint_round_trip(n,n,&os,&ot,&ns,&nt,&pv,&pe,0,&state).unwrap();
        assert_eq!(result,Ok(()));
        let b=(os.len()+ot.len()+ns.len()+nt.len()+pv.len()+pe.len()) as u128*8+core::mem::size_of::<CancellationState>() as u128;
        let dv=u128::from(n)*8; let de=m as u128*8; let db=(u128::from(n).max(m as u128)+7)/8;
        let plan=workspace_plan(n,m as u64).unwrap();
        assert_eq!([plan.0.allocation_bytes(),plan.1.allocation_bytes(),plan.2.allocation_bytes()].map(u128::from),[dv,de,db]);
        assert_eq!(u128::from(snap.borrowed),b);
        assert_eq!(snap.state,LedgerState::Sealed); assert_eq!(snap.used,snap.exit); assert_eq!(snap.pending,0);
        assert_eq!(u128::from(snap.high_water),b+u128::from(snap.exit)+dv+de+db);
        assert_eq!(snap.limit,snap.high_water);
        std::println!("n={n} m={m} bitmap完整容量={db} 两次prepare/reset通过，snapshot={snap:?}");
    }
}

#[test]
fn each_allocation_budget_failure_releases_predecessors_before_seal() {
    let os=[0];let ot=[0];let ns=[0];let nt=[0];let pv=[0,1];let pe=[0];
    let state=CancellationState::new();
    let b=borrowed_bytes(&os,&ot,&ns,&nt,&pv,&pe).unwrap(); let e=host_control_cost().unwrap();
    let (dv,de,db)=(16,8,1);
    for (shortfall,live_peak) in [(db+de+1,0),(db+1,dv),(1,dv+de)] {
        let (result,snap)=endpoint_round_trip(2,2,&os,&ot,&ns,&nt,&pv,&pe,shortfall,&state).unwrap();
        assert_eq!(result.unwrap_err().code,ErrorCode::BudgetExceeded);
        assert_eq!(snap.state,LedgerState::Sealed); assert_eq!(snap.used,e); assert_eq!(snap.pending,0);
        assert_eq!(snap.high_water,b+e+live_peak);
        assert_eq!(snap.limit,b+e+dv+de+db);
    }
    assert_eq!(endpoint_round_trip(2,2,&os,&ot,&ns,&nt,&pv,&pe,dv+de+db+1,&state).unwrap_err().code,ErrorCode::BudgetExceeded);
    assert_eq!(endpoint_round_trip(2,2,&os,&ot,&ns,&nt,&pv,&pe,b+e+dv+de+db+1,&state).unwrap_err().code,ErrorCode::RepresentationCapacityExceeded);
}

#[test]
fn source_and_candidate_rejections_empty_and_precancel_have_real_terminal_state() {
    let os=[0];let ot=[0,0,0];let ns=[0];let nt=[0];let pv=[0,1];let pe=[0];
    let state=CancellationState::new();
    let b=borrowed_bytes(&os,&ot,&ns,&nt,&pv,&pe).unwrap();
    let (result,snap)=endpoint_round_trip(2,2,&os,&ot,&ns,&nt,&pv,&pe,0,&state).unwrap();
    assert_eq!(result.unwrap_err().code,ErrorCode::CandidateRejected);
    assert_eq!(snap.borrowed,b); assert_eq!(snap.high_water,b+snap.exit); assert_eq!(snap.used,snap.exit);
    assert_eq!(snap.state,LedgerState::Sealed);assert_eq!(snap.pending,0);
    let good_ot=[0];let bad_p=[0,0];
    let (result,snap)=endpoint_round_trip(2,2,&os,&good_ot,&ns,&nt,&bad_p,&pe,0,&state).unwrap();
    assert_eq!(result.unwrap_err().code,ErrorCode::CandidateRejected);
    assert_eq!(snap.high_water,snap.limit);assert_eq!(snap.used,snap.exit);assert_eq!(snap.pending,0);assert_eq!(snap.state,LedgerState::Sealed);
    let wrong_nt=[1];
    let (result,snap)=endpoint_round_trip(2,2,&os,&good_ot,&ns,&wrong_nt,&pv,&pe,0,&state).unwrap();
    assert_eq!(result.unwrap_err().code,ErrorCode::CandidateRejected);assert_eq!(snap.high_water,snap.limit);assert_eq!(snap.used,snap.exit);assert_eq!(snap.state,LedgerState::Sealed);
    let a=[];let b=[];let c=[];let d=[];let v=[];let e=[];
    let (result,snap)=endpoint_round_trip(0,0,&a,&b,&c,&d,&v,&e,0,&state).unwrap();
    assert_eq!(result,Ok(()));assert_eq!(snap.borrowed,core::mem::size_of::<CancellationState>() as u64);
    assert_eq!(snap.high_water,snap.limit);assert_eq!(snap.used,snap.exit);assert_eq!(snap.pending,0);assert_eq!(snap.state,LedgerState::Sealed);
    state.request_cancel();
    assert_eq!(endpoint_round_trip(u64::MAX,u64::MAX,&os,&ot,&ns,&nt,&pv,&pe,u64::MAX,&state).unwrap_err().code,ErrorCode::Cancelled);
}

#[test]
fn finish_same_state_final_cancel_preserves_business_error_and_seal_failure_is_outer() {
    let os=[0];let ot=[0];let ns=[0];let good_nt=[0];let bad_nt=[1];let pv=[0,1];let pe=[0];
    let e=host_control_cost().unwrap();
    for (nt,expected) in [(&good_nt,Ok(())),(&bad_nt,Err(Error::new(ErrorCode::CandidateRejected)))] {
        let state=CancellationState::new();
        let b=borrowed_bytes(&os,&ot,&ns,nt,&pv,&pe).unwrap();
        let (v_layout,e_layout,m_layout)=workspace_plan(2,1).unwrap();
        let d=v_layout.allocation_bytes()+e_layout.allocation_bytes()+m_layout.allocation_bytes();
        let ledger=ResourceLedger::new(b,e,b+e+d,b+e+d).unwrap();
        let business=run(2,2,&os,&ot,&ns,nt,&pv,&pe,v_layout,e_layout,m_layout,&ledger,state.token());
        assert_eq!(business,expected);
        let released=ledger.snapshot();
        assert_eq!(released.state,LedgerState::Open);assert_eq!(released.used,e);assert_eq!(released.pending,0);
        assert_eq!(released.high_water,released.limit);
        state.request_cancel();
        let (result,snap)=finish(business,&ledger,state.token()).unwrap();
        let terminal=if expected.is_ok() { Err(Error::new(ErrorCode::Cancelled)) } else { expected };
        assert_eq!(result,terminal);assert_eq!(snap.state,LedgerState::Sealed);assert_eq!(snap.used,e);assert_eq!(snap.pending,0);
    }
    let ledger=ResourceLedger::new(0,e,e,e).unwrap();ledger.seal().unwrap();
    assert_eq!(finish(Ok(()),&ledger,T::empty()).unwrap_err().code,ErrorCode::InternalInvariantViolation);
}
