use cosmos_foundation::{CancellationState,Result};use cosmos_runtime::LedgerState;
use super::host::{origins_round_trip,Outcome};
/// 十实际非空输入与state在宿主边界外核不重叠，语义oracle由生产/检查测试另核。
pub(super) fn sample(case:usize,shortfall:u64,state:&CancellationState)->Result<Outcome>{
 let os=[0,0,0,2];let ot=[0,1,1,0,0];let ns=if case==4{[0,1,0,1]}else{[1,1,0,1]};let nt=[3,3,1,1];
 let pv=if case==3{[2,0,0,1]}else{[2,0,3,1]};let pe=[1,2,3,0];let vo=if case==2{[0,3,2,4,6]}else{[0,3,3,4,6]};let vt=[2,0,2,1,3,1];let eo=[0,0,2,4,5];let et=if case==6{[3,3,0,2,5]}else{[3,3,0,2,1]};
 let actual_ot=if case==1{&ot[..]}else{&ot[..4]};
 let inputs:[&[u64];10]=[&os,actual_ot,&ns,&nt,&pv,&pe,&vo,&vt,&eo,&et];
 for i in 0..inputs.len(){for j in i+1..inputs.len(){let a=inputs[i].as_ptr() as usize;let b=inputs[j].as_ptr() as usize;assert!(a+inputs[i].len()*8<=b||b+inputs[j].len()*8<=a);}}
 let state_start=core::ptr::from_ref(state) as usize;for input in inputs{let start=input.as_ptr() as usize;assert!(start+input.len()*8<=state_start||state_start+core::mem::size_of::<CancellationState>()<=start);}
 origins_round_trip(4,if case==5{5}else{4},5,&os,actual_ot,&ns,&nt,&pv,&pe,&vo,&vt,&eo,&et,shortfall,state)
}
#[test]fn origins_seven_owner_oracle_exact_capacity_b_d_and_release(){let state=CancellationState::new();let(result,s)=sample(0,0,&state).unwrap();assert_eq!(result,Ok(()));assert_eq!(s.borrowed,45*8+core::mem::size_of::<CancellationState>()as u64);assert_eq!(s.high_water,s.borrowed+s.exit+233);assert_eq!(s.limit,s.high_water);assert_eq!(s.used,s.exit);assert_eq!(s.pending,0);assert_eq!(s.state,LedgerState::Sealed);}
#[test]fn origins_empty_graph_two_real_offset_owners_count_state_and_input(){
 let state=CancellationState::new();let vo=[0];let eo=[0];assert_ne!(vo.as_ptr(),eo.as_ptr());let(result,s)=origins_round_trip(0,0,0,&[],&[],&[],&[],&[],&[],&vo,&[],&eo,&[],0,&state).unwrap();
 assert_eq!(result,Ok(()));assert_eq!(s.borrowed,16+core::mem::size_of::<CancellationState>()as u64);assert_eq!(s.high_water,s.borrowed+s.exit+16);assert_eq!(s.limit,s.high_water);assert_eq!(s.used,s.exit);assert_eq!(s.pending,0);assert_eq!(s.state,LedgerState::Sealed);
}
