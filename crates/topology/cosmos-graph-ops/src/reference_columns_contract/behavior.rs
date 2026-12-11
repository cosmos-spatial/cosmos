use cosmos_foundation::CancellationState;use cosmos_runtime::LedgerState;use super::host::{references_round_trip,Outcome};
/// 测试输入九个实际非空范围及独立state逐对核不重叠，不假定常量去重布局。
pub(super) fn separated(columns:&[(*const u8,usize)],state:&CancellationState){
 for(i,(a,n))in columns.iter().enumerate(){if *n==0{continue;}let start=*a as usize;let end=start.checked_add(*n).unwrap();let sp=state as *const CancellationState as usize;let se=sp+core::mem::size_of::<CancellationState>();assert!(end<=sp||se<=start);
  for(b,m)in &columns[i+1..]{if *m==0{continue;}let bs=*b as usize;let be=bs.checked_add(*m).unwrap();assert!(end<=bs||be<=start);}
 }
}
pub(super) fn sample(case:u8,shortfall:u64,state:&CancellationState)->cosmos_foundation::Result<Outcome>{
 let os=[0,0,0,2];let ot=[0,1,1,0];let ns=[1,1,0,1];let mut nt=[3,3,1,1];if case==5{nt[0]=0;}
 let pv=[2,0,3,1];let mut pe=[1,2,3,0];if case==4{pe[3]=3;}
 let values5=[3,2,3,1,0];let mut a=[3,2,3,1];if case==3{a[0]=4;}let b=[1,u64::MAX,3,0];let mut marked=[1,0,1,1];if case==2{marked[0]=255;}
 let a=if case==1{&values5[..]}else{&a[..]};
 separated(&[(os.as_ptr().cast(),32),(ot.as_ptr().cast(),32),(ns.as_ptr().cast(),32),(nt.as_ptr().cast(),32),(pv.as_ptr().cast(),32),(pe.as_ptr().cast(),32),(a.as_ptr().cast(),a.len()*8),(b.as_ptr().cast(),32),(marked.as_ptr(),4)],state);
 references_round_trip(4,if case==6{5}else{4},&os,&ot,&ns,&nt,&pv,&pe,a,&b,&marked,shortfall,state)
}
#[test]fn true_six_owner_round_trip_and_empty_none_domains(){
 let state=CancellationState::new();let(r,s)=sample(0,0,&state).unwrap();assert_eq!(r,Ok(()));assert_eq!(s.high_water,s.limit);assert_eq!(s.borrowed,32*8+4+core::mem::size_of::<CancellationState>() as u64);assert_eq!(s.used,s.exit);assert_eq!(s.pending,0);assert_eq!(s.state,LedgerState::Sealed);
 let(r,s)=references_round_trip(0,0,&[],&[],&[],&[],&[],&[],&[],&[],&[],0,&state).unwrap();assert_eq!(r,Ok(()));assert_eq!(s.borrowed,core::mem::size_of::<CancellationState>() as u64);assert_eq!(s.high_water,s.limit);assert_eq!(s.used,s.exit);assert_eq!(s.pending,0);assert_eq!(s.state,LedgerState::Sealed);
 let pv=[1,0];let vals=[u64::MAX,0];let marked=[0,0];separated(&[(pv.as_ptr().cast(),16),(vals.as_ptr().cast(),16),(marked.as_ptr(),2)],&state);
 let(r,s)=references_round_trip(2,2,&[],&[],&[],&[],&pv,&[],&[],&vals,&marked,0,&state).unwrap();assert_eq!(r,Ok(()));assert_eq!(s.high_water,s.limit);assert_eq!(s.used,s.exit);
}
