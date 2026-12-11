use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode};use cosmos_runtime::{ResourceLedger,LedgerState};use super::{host::{borrowed_bytes,workspace_plan,run,finish},host_cost::host_control_cost};
#[test]fn real_run_releases_before_same_state_final_cancel_and_preserves_business_error(){
 for bad in [false,true]{let os=[0];let ot=[0];let ns=[0];let nt=[if bad{1}else{0}];let pv=[0,1];let pe=[0];let a=[1];let b=[0,u64::MAX];let marked=[1,0];let state=CancellationState::new();
 super::behavior::separated(&[(os.as_ptr().cast(),8),(ot.as_ptr().cast(),8),(ns.as_ptr().cast(),8),(nt.as_ptr().cast(),8),(pv.as_ptr().cast(),16),(pe.as_ptr().cast(),8),(a.as_ptr().cast(),8),(b.as_ptr().cast(),16),(marked.as_ptr(),2)],&state);
 let borrowed=borrowed_bytes(&os,&ot,&ns,&nt,&pv,&pe,&a,&b,&marked).unwrap();let e=host_control_cost().unwrap();let(v,ed,bits,p)=workspace_plan(2,1).unwrap();let d=2*v.allocation_bytes()+2*ed.allocation_bytes()+bits.allocation_bytes()+p.allocation_bytes();let ledger=ResourceLedger::new(borrowed,e,borrowed+e+d,borrowed+e+d).unwrap();
 let business=run(2,2,&os,&ot,&ns,&nt,&pv,&pe,&a,&b,&marked,v,ed,bits,p,&ledger,state.token());assert_eq!(business,if bad{Err(Error::new(ErrorCode::CandidateRejected))}else{Ok(())});let released=ledger.snapshot();assert_eq!(released.used,e);assert_eq!(released.pending,0);assert_eq!(released.state,LedgerState::Open);assert_eq!(released.high_water,released.limit);
 state.request_cancel();let(result,s)=finish(business,&ledger,state.token()).unwrap();assert_eq!(result.unwrap_err().code,if bad{ErrorCode::CandidateRejected}else{ErrorCode::Cancelled});assert_eq!(s.state,LedgerState::Sealed);assert_eq!(s.used,e);assert_eq!(s.pending,0);
 }
}
#[test]fn seal_failure_is_outer_and_precedes_business_and_cancel(){
 let e=host_control_cost().unwrap();let ledger=ResourceLedger::new(0,e,e,e).unwrap();ledger.seal().unwrap();let state=CancellationState::new();state.request_cancel();
 for business in [Ok(()),Err(Error::new(ErrorCode::CandidateRejected))]{assert_eq!(finish(business,&ledger,state.token()).unwrap_err().code,ErrorCode::InternalInvariantViolation);}
 assert_eq!(finish(Ok(()),&ledger,CancellationToken::empty()).unwrap_err().code,ErrorCode::InternalInvariantViolation);
}
