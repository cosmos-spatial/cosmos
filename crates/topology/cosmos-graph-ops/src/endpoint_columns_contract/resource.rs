use cosmos_foundation::{CancellationState,ErrorCode};
use cosmos_runtime::LedgerState;
use super::{behavior::sample,host_cost::host_control_cost};
#[test] fn fifth_owner_budget_rejects_after_four_and_outer_boundaries(){
 let state=CancellationState::new();let b=16*8+core::mem::size_of::<CancellationState>() as u64;let e=host_control_cost().unwrap();let d=129;
 let(r,s)=sample(0,1,&state).unwrap();assert_eq!(r.unwrap_err().code,ErrorCode::BudgetExceeded);assert_eq!(s.high_water,b+e+d-32);assert_eq!(s.used,e);assert_eq!(s.pending,0);assert_eq!(s.state,LedgerState::Sealed);
 assert_eq!(sample(0,d+1,&state).unwrap_err().code,ErrorCode::BudgetExceeded);assert_eq!(sample(0,b+e+d+1,&state).unwrap_err().code,ErrorCode::RepresentationCapacityExceeded);
}
#[test] fn source_before_allocation_and_all_map_errors_after_allocation_release(){
 let state=CancellationState::new();for case in 1..5{let(r,s)=sample(case,0,&state).unwrap();assert_eq!(r.unwrap_err().code,ErrorCode::CandidateRejected);assert_eq!(s.high_water,if case==1{s.borrowed+s.exit}else{s.limit});assert_eq!(s.used,s.exit);assert_eq!(s.pending,0);assert_eq!(s.state,LedgerState::Sealed);}
 state.request_cancel();assert_eq!(sample(0,u64::MAX,&state).unwrap_err().code,ErrorCode::Cancelled);
}
