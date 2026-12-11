use cosmos_foundation::{CancellationState,ErrorCode as C};use cosmos_runtime::LedgerState;use super::{behavior::sample,host_cost::host_control_cost};
#[test]fn sixth_owner_budget_rejection_and_planning_boundaries(){
 let state=CancellationState::new();let b=32*8+4+core::mem::size_of::<CancellationState>() as u64;let e=host_control_cost().unwrap();let plan=super::host::workspace_plan(4,4).unwrap();let(v,ed,bits,p)=plan;
 assert_eq!([v.allocation_bytes(),ed.allocation_bytes(),bits.allocation_bytes(),p.allocation_bytes()],[32,32,1,4]);
 let d=2*v.allocation_bytes()+2*ed.allocation_bytes()+bits.allocation_bytes()+p.allocation_bytes();assert_eq!(d,133);
 let(r,s)=sample(0,1,&state).unwrap();assert_eq!(r.unwrap_err().code,C::BudgetExceeded);assert_eq!(s.high_water,b+e+d-ed.allocation_bytes());assert_eq!(s.used,e);assert_eq!(s.pending,0);assert_eq!(s.state,LedgerState::Sealed);
 assert_eq!(sample(0,d+1,&state).unwrap_err().code,C::BudgetExceeded);assert_eq!(sample(0,b+e+d+1,&state).unwrap_err().code,C::RepresentationCapacityExceeded);
}
#[test]fn pre_owner_schema_and_post_owner_map_endpoint_errors_release_and_charge_full_ranges(){
 let state=CancellationState::new();
 for case in 1..=6{let(r,s)=sample(case,0,&state).unwrap();assert_eq!(r.unwrap_err().code,if case==6{C::ContractMismatch}else{C::CandidateRejected});assert_eq!(s.high_water,if case<=3{s.borrowed+s.exit}else{s.limit});assert_eq!(s.used,s.exit);assert_eq!(s.pending,0);assert_eq!(s.state,LedgerState::Sealed);if case==1{assert_eq!(s.borrowed,32*8+4+8+core::mem::size_of::<CancellationState>() as u64);}}
 let os=[4];let ot=[0];let ns=[0];let nt=[0];let pv=[0];let pe=[0];let a=[0];let b=[0];let marked=[1];
 super::behavior::separated(&[(os.as_ptr().cast(),8),(ot.as_ptr().cast(),8),(ns.as_ptr().cast(),8),(nt.as_ptr().cast(),8),(pv.as_ptr().cast(),8),(pe.as_ptr().cast(),8),(a.as_ptr().cast(),8),(b.as_ptr().cast(),8),(marked.as_ptr(),1)],&state);
 let(r,s)=super::host::references_round_trip(1,1,&os,&ot,&ns,&nt,&pv,&pe,&a,&b,&marked,0,&state).unwrap();assert_eq!(r.unwrap_err().code,C::CandidateRejected);assert_eq!(s.high_water,s.borrowed+s.exit);assert_eq!(s.used,s.exit);
 state.request_cancel();assert_eq!(sample(0,u64::MAX,&state).unwrap_err().code,C::Cancelled);
}
