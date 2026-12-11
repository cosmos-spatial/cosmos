use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode};use cosmos_runtime::{ResourceLedger,LedgerState};
use super::{host::{borrowed_bytes,workspace_plan,run,finish},host_cost::host_control_cost};
#[test]fn origins_actual_release_then_same_state_final_cancel_keeps_existing_business_error(){
 for bad in[false,true]{let os=[0];let ot=[0];let ns=[0];let nt=[if bad{1}else{0}];let pv=[0,1];let pe=[0];let vo=[0,1,1];let vt=[0];let eo=[0,1];let et=[0];let state=CancellationState::new();
 let b=borrowed_bytes(&os,&ot,&ns,&nt,&pv,&pe,&vo,&vt,&eo,&et).unwrap();let e=host_control_cost().unwrap();let(v,edge,bits,vol,vtl,eol,etl)=workspace_plan(2,1,1,1).unwrap();let d=v.allocation_bytes()+edge.allocation_bytes()+bits.allocation_bytes()+vol.allocation_bytes()+vtl.allocation_bytes()+eol.allocation_bytes()+etl.allocation_bytes();let ledger=ResourceLedger::new(b,e,b+e+d,b+e+d).unwrap();
 let business=run(2,2,1,&os,&ot,&ns,&nt,&pv,&pe,&vo,&vt,&eo,&et,v,edge,bits,vol,vtl,eol,etl,&ledger,state.token());assert_eq!(business,if bad{Err(Error::new(ErrorCode::CandidateRejected))}else{Ok(())});let released=ledger.snapshot();assert_eq!(released.used,e);assert_eq!(released.pending,0);assert_eq!(released.state,LedgerState::Open);assert_eq!(released.high_water,released.limit);
 state.request_cancel();let(result,s)=finish(business,&ledger,state.token()).unwrap();assert_eq!(result.unwrap_err().code,if bad{ErrorCode::CandidateRejected}else{ErrorCode::Cancelled});assert_eq!(s.state,LedgerState::Sealed);assert_eq!(s.used,e);assert_eq!(s.pending,0);
 }
}
#[test]fn origins_seal_failure_is_outer_without_fabricated_outcome(){let e=host_control_cost().unwrap();let ledger=ResourceLedger::new(0,e,e,e).unwrap();ledger.seal().unwrap();assert_eq!(finish(Err(Error::new(ErrorCode::CandidateRejected)),&ledger,CancellationToken::empty()).unwrap_err().code,ErrorCode::InternalInvariantViolation);}
