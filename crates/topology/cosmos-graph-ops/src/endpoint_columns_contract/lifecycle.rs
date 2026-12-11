use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode};
use cosmos_graph_schema::DirectedGraphSource;
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerState};
use super::{host,host_cost::host_control_cost};
#[test] fn real_run_releases_before_seal_same_state_final_cancel_and_original_error(){
 for bad in [false,true]{let os=[0];let ot=[0];let pv=[0,if bad{0}else{1}];let pe=[0];let state=CancellationState::new();let b=host::borrowed_bytes(&os,&ot,&pv,&pe).unwrap();let e=host_control_cost().unwrap();let(v,edge,bits)=host::workspace_plan(2,1).unwrap();let d=v.allocation_bytes()+3*edge.allocation_bytes()+bits.allocation_bytes();let ledger=ResourceLedger::new(b,e,b+e+d,b+e+d).unwrap();
 let business=host::run(2,&os,&ot,&pv,&pe,v,edge,bits,&ledger,state.token());assert_eq!(business,if bad{Err(Error::new(ErrorCode::CandidateRejected))}else{Ok(())});let released=ledger.snapshot();assert_eq!(released.used,e);assert_eq!(released.pending,0);assert_eq!(released.state,LedgerState::Open);assert_eq!(released.high_water,released.limit);
 state.request_cancel();let(r,s)=host::finish(business,&ledger,state.token()).unwrap();assert_eq!(r.unwrap_err().code,if bad{ErrorCode::CandidateRejected}else{ErrorCode::Cancelled});assert_eq!(s.state,LedgerState::Sealed);assert_eq!(s.used,e);
 }
}
#[test] fn phase_boundary_cancellation_does_not_deliver_final_success(){
 let os=[0];let ot=[0];let pv=[0];let pe=[0];let c=CancellationToken::empty();let old=DirectedGraphSource::new(1,&os,&ot,c).unwrap();let(v,e,b)=host::workspace_plan(1,1).unwrap();let control=host_control_cost().unwrap();let borrowed=host::borrowed_bytes(&os,&ot,&pv,&pe).unwrap();let limit=borrowed+control+v.allocation_bytes()+3*e.allocation_bytes()+b.allocation_bytes();let ledger=ResourceLedger::new(borrowed,control,limit,limit).unwrap();
 let mut qv=BudgetedBuffer::try_allocate(&ledger,v).unwrap();let mut qe=BudgetedBuffer::try_allocate(&ledger,e).unwrap();let mut marks=BudgetedBuffer::try_allocate(&ledger,b).unwrap();let mut so=BudgetedBuffer::try_allocate(&ledger,e).unwrap();let mut to=BudgetedBuffer::try_allocate(&ledger,e).unwrap();
 {let mut s=so.loan();let mut t=to.loan();let cancelled=CancellationState::new();cancelled.request_cancel();
 assert_eq!(host::generate(&old,&pv,&pe,&mut qv,&mut qe,&mut marks,&mut s,&mut t,cancelled.token()).unwrap_err().code,ErrorCode::Cancelled);assert_eq!((s.len(),t.len()),(0,0));
 host::generate(&old,&pv,&pe,&mut qv,&mut qe,&mut marks,&mut s,&mut t,c).unwrap();
 assert_eq!(DirectedGraphSource::new(1,s.as_slice(),t.as_slice(),cancelled.token()).err().unwrap().code,ErrorCode::Cancelled);
 let new=DirectedGraphSource::new(1,s.as_slice(),t.as_slice(),c).unwrap();assert_eq!(host::final_check(&old,&new,&pv,&pe,&mut qv,&mut qe,&mut marks,cancelled.token()).unwrap_err().code,ErrorCode::Cancelled);assert_eq!(s.as_slice(),[0]);assert_eq!(t.as_slice(),[0]);}
 drop(to);drop(so);drop(marks);drop(qe);drop(qv);assert_eq!(ledger.snapshot().used,control);ledger.seal().unwrap();
}
#[test] fn seal_failure_is_outer_error(){let e=host_control_cost().unwrap();let ledger=ResourceLedger::new(0,e,e,e).unwrap();ledger.seal().unwrap();assert_eq!(host::finish(Ok(()),&ledger,CancellationToken::empty()).unwrap_err().code,ErrorCode::InternalInvariantViolation);}
