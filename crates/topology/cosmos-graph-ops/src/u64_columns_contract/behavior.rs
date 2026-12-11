use cosmos_foundation::{CancellationState,Result};
use cosmos_runtime::LedgerState;
use super::host::{columns_round_trip,Outcome};
/// 测试驱动的十二个具名输入与state分离，全部实际尾部交给真实宿主计B。
pub(super) fn sample(case:usize,shortfall:u64,state:&CancellationState)->Result<Outcome>{
 let os=[0,0,0,2];let ot=[0,1,1,0,0];let ns=if case==5{[0,1,0,1]}else{[1,1,0,1]};let nt=[3,3,1,1];
 let pv=if case==4{[2,0,0,1]}else{[2,0,3,1]};let pe=[1,2,3,0];
 let vf=[10,20,30,40];let vp=[0,u64::MAX,u64::MAX,7,11];let ef=[100,200,300,400];let ep=[u64::MAX,0,u64::MAX,99];let vm=if case==3{[1,2,1,1]}else{[1,0,1,1]};let em=[0,1,1,0];
 columns_round_trip(4,if case==6{5}else{4},&os,if case==1{&ot}else{&ot[..4]},&ns,&nt,&pv,&pe,&vf,if case==2{&vp}else{&vp[..4]},&ef,&ep,&vm,&em,shortfall,state)
}
#[test]fn nine_owner_oracle_round_trip_and_exact_full_capacity(){
 let state=CancellationState::new();let (result,s)=sample(0,0,&state).unwrap();assert_eq!(result,Ok(()));
 let b=10*4*8+2*4+core::mem::size_of::<CancellationState>() as u64;let d=3*32+3*32+1+4+4;
 assert_eq!(s.borrowed,b);assert_eq!(s.high_water,b+s.exit+d);assert_eq!(s.limit,s.high_water);assert_eq!(s.used,s.exit);assert_eq!(s.pending,0);assert_eq!(s.state,LedgerState::Sealed);
}
#[test]fn empty_nine_zero_owners_still_count_state_and_all_control(){
 let state=CancellationState::new();let (result,s)=columns_round_trip(0,0,&[],&[],&[],&[],&[],&[],&[],&[],&[],&[],&[],&[],0,&state).unwrap();
 assert_eq!(result,Ok(()));assert_eq!(s.borrowed,core::mem::size_of::<CancellationState>() as u64);assert_eq!(s.high_water,s.limit);assert_eq!(s.used,s.exit);assert_eq!(s.pending,0);assert_eq!(s.state,LedgerState::Sealed);
}