use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode};
use cosmos_runtime::{ResourceLedger,LedgerState};
use super::{host::{borrowed_bytes,workspace_plan,run,finish},host_cost::host_control_cost};
#[test]fn actual_run_released_then_same_state_final_cancel_preserves_business_error(){
 for bad in [false,true]{let os=[0];let ot=[0];let ns=[0];let nt=[if bad{1}else{0}];let pv=[0,1];let pe=[0];let vf=[0,0];let vp=[11,12];let ef=[1];let ep=[99];let vm=[0,0];let em=[0];let state=CancellationState::new();
 let b=borrowed_bytes(&os,&ot,&ns,&nt,&pv,&pe,&vf,&vp,&ef,&ep,&vm,&em).unwrap();let e=host_control_cost().unwrap();let (v,edge,bits,v8,e8)=workspace_plan(2,1).unwrap();let d=3*v.allocation_bytes()+3*edge.allocation_bytes()+bits.allocation_bytes()+v8.allocation_bytes()+e8.allocation_bytes();let ledger=ResourceLedger::new(b,e,b+e+d,b+e+d).unwrap();
 let business=run(2,2,&os,&ot,&ns,&nt,&pv,&pe,&vf,&vp,&ef,&ep,&vm,&em,v,edge,bits,v8,e8,&ledger,state.token());
 assert_eq!(business,if bad{Err(Error::new(ErrorCode::CandidateRejected))}else{Ok(())});let released=ledger.snapshot();assert_eq!(released.used,e);assert_eq!(released.pending,0);assert_eq!(released.state,LedgerState::Open);assert_eq!(released.high_water,released.limit);
 state.request_cancel();let(result,s)=finish(business,&ledger,state.token()).unwrap();assert_eq!(result.unwrap_err().code,if bad{ErrorCode::CandidateRejected}else{ErrorCode::Cancelled});assert_eq!(s.state,LedgerState::Sealed);assert_eq!(s.used,e);assert_eq!(s.pending,0);
 }
}
#[test]fn seal_failure_is_outer_without_fabricated_outcome(){let e=host_control_cost().unwrap();let ledger=ResourceLedger::new(0,e,e,e).unwrap();ledger.seal().unwrap();assert_eq!(finish(Ok(()),&ledger,CancellationToken::empty()).unwrap_err().code,ErrorCode::InternalInvariantViolation);}