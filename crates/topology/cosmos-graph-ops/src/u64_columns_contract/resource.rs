use cosmos_foundation::{CancellationState,ErrorCode};
use cosmos_runtime::LedgerState;
use super::{behavior::sample,host_cost::host_control_cost};
#[test]fn last_of_nine_budget_rejects_after_eight_and_new_or_subtraction_boundaries(){
 let state=CancellationState::new();let b=10*4*8+2*4+core::mem::size_of::<CancellationState>() as u64;let e=host_control_cost().unwrap();let d=201;
 let (r,s)=sample(0,1,&state).unwrap();assert_eq!(r.unwrap_err().code,ErrorCode::BudgetExceeded);assert_eq!(s.high_water,b+e+d-4);assert_eq!(s.used,e);assert_eq!(s.pending,0);assert_eq!(s.state,LedgerState::Sealed);
 assert_eq!(sample(0,d+1,&state).unwrap_err().code,ErrorCode::BudgetExceeded);
 assert_eq!(sample(0,b+e+d+1,&state).unwrap_err().code,ErrorCode::RepresentationCapacityExceeded);
}
#[test]fn preallocation_shape_marker_and_postallocation_map_endpoint_errors_all_release(){
 let state=CancellationState::new();for case in 1..7{let(r,s)=sample(case,0,&state).unwrap();assert_eq!(r.unwrap_err().code,if case==6{ErrorCode::ContractMismatch}else{ErrorCode::CandidateRejected});
 assert_eq!(s.high_water,if case<=3{s.borrowed+s.exit}else{s.limit});assert_eq!(s.used,s.exit);assert_eq!(s.pending,0);assert_eq!(s.state,LedgerState::Sealed);
 if case<=2{assert_eq!(s.borrowed,10*4*8+2*4+8+core::mem::size_of::<CancellationState>() as u64);}}
 state.request_cancel();assert_eq!(sample(0,u64::MAX,&state).unwrap_err().code,ErrorCode::Cancelled);
}