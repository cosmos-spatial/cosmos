//! 双owner真实准入、六阶段取消、释放次序及完整独立费用验证。
mod host;mod run;mod scratch;mod split;mod cost;mod reference;mod phase_cost;mod phase_reference;mod phases;
use core::{cmp::Ordering,mem::size_of};
use cosmos_foundation::{CancellationState,ErrorCode,Result};
use cosmos_runtime::LedgerState;
use host::{gcd_round_trip,after_run_cancel_round_trip,Out};
fn code<T>(r:Result<T>,c:ErrorCode) {match r {Err(e)=>{assert_eq!(e.code,c);assert_eq!((e.stage,e.input_index),(None,None));},Ok(_)=>panic!("预期错误")}}
fn snapshot(out:&Out,arrays:u64,g:u64,s:u64,peak_payload:u64,phase:bool) {
    let control=if phase {phase_reference::model()[7]}else{reference::model()[5]};let runtime=reference::runtime2();
    assert_eq!(u128::from(out.1.exit),control+runtime);assert_eq!(out.1.state,LedgerState::Sealed);assert_eq!(out.1.pending,0);assert_eq!(out.1.used,out.1.exit);
    assert_eq!(out.1.borrowed,arrays+size_of::<CancellationState>() as u64);assert_eq!(out.1.limit,out.1.borrowed+out.1.exit+g+s);assert_eq!(out.1.high_water,out.1.borrowed+out.1.exit+peak_payload);
}
#[test]
fn independent_g_survives_true_scratch_release_in_zero_small_and_long_rounds() {
    {let l=[];let r=[];let expected=[];let state=CancellationState::new();let out=gcd_round_trip(&l,&r,&expected,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));snapshot(&out,0,4,12,16,false);assert_eq!(out.1.reserved,out.1.limit);std::println!("RBF08H_ZERO {:?}",out.1);}
    {let l=[48];let r=[18];let expected=[6];let state=CancellationState::new();let out=gcd_round_trip(&l,&r,&expected,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));snapshot(&out,12,4,12,16,false);assert_eq!((l,r,expected),([48],[18],[6]));std::println!("RBF08H_SMALL {:?}",out.1);}
    {let l=[0xffff_fffd];let r=[u32::MAX];let expected=[1];let state=CancellationState::new();let out=gcd_round_trip(&l,&r,&expected,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));snapshot(&out,12,4,24,28,false);assert_eq!((l,r,expected),([0xffff_fffd],[u32::MAX],[1]));std::println!("RBF08H_ROTATION {:?}",out.1);}
    {let mut l=[0;257];l[256]=1;let r=[u32::MAX;256];let expected=[1];let state=CancellationState::new();let out=gcd_round_trip(&l,&r,&expected,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));snapshot(&out,2056,1028,3084,4112,false);assert_eq!(l[256],1);assert!(l[..256].iter().all(|&w|w==0));assert_eq!(r,[u32::MAX;256]);std::println!("RBF08H_LONG {:?}",out.1);}
}
#[test]
fn two_sequential_allocations_have_distinct_budget_peaks_and_late_error_priority() {
    for (shortfall,peak) in [(1,4),(12,4),(13,0),(16,0)] {let l=[48];let r=[18];let expected=[6];let state=CancellationState::new();let out=gcd_round_trip(&l,&r,&expected,&state,shortfall).unwrap();code(out.0,ErrorCode::BudgetExceeded);snapshot(&out,12,4,12,peak,false);assert_eq!(out.1.reserved,out.1.limit-shortfall);std::println!("RBF08H_BUDGET shortfall={shortfall} {:?}",out.1);}
    {let l=[48];let r=[18];let expected=[6];let state=CancellationState::new();code(gcd_round_trip(&l,&r,&expected,&state,17),ErrorCode::BudgetExceeded);}
    {let l=[48];let r=[18];let expected=[6];let state=CancellationState::new();code(gcd_round_trip(&l,&r,&expected,&state,u64::MAX),ErrorCode::RepresentationCapacityExceeded);}
    {let l=[48];let r=[18];let expected=[6];let state=CancellationState::new();let out=after_run_cancel_round_trip(&l,&r,&expected,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,12,4,12,16,false);std::println!("RBF08H_LATE_SUCCESS {:?}",out.1);}
    {let l=[48];let r=[18];let expected=[6];let state=CancellationState::new();let out=after_run_cancel_round_trip(&l,&r,&expected,&state,1).unwrap();code(out.0,ErrorCode::BudgetExceeded);snapshot(&out,12,4,12,4,false);std::println!("RBF08H_LATE_ERROR {:?}",out.1);}
}
#[test]
fn six_actual_stage_cancellations_release_complete_storage_before_seal() {
    {let mut l=[0;257];l[256]=1;let r=[];let state=CancellationState::new();let out=phases::fill_g_round_trip(&l,&r,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,1028,1028,3084,1028,true);std::println!("RBF08H_PHASE_FILL_G {:?}",out.1);}
    {let mut l=[0;257];l[256]=1;let r=[];let state=CancellationState::new();let out=phases::fill_scratch_round_trip(&l,&r,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,1028,1028,3084,4112,true);std::println!("RBF08H_PHASE_FILL_SCRATCH {:?}",out.1);}
    {let mut l=[0;257];l[256]=1;let r=[];let state=CancellationState::new();let out=phases::initial_copy_round_trip(&l,&r,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,1028,1028,3084,4112,true);std::println!("RBF08H_PHASE_INITIAL_COPY {:?}",out.1);}
    {let l=[0xffff_fffd];let r=[u32::MAX];let state=CancellationState::new();let out=phases::rotation_round_trip(&l,&r,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,8,4,24,28,true);std::println!("RBF08H_PHASE_ROTATION {:?}",out.1);}
    {let mut l=[0;257];l[256]=1;let r=[];let state=CancellationState::new();let out=phases::final_copy_round_trip(&l,&r,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,1028,1028,3084,4112,true);std::println!("RBF08H_PHASE_FINAL_COPY {:?}",out.1);}
    {let l=[48];let r=[18];let state=CancellationState::new();let out=phases::finish_round_trip(&l,&r,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,8,4,12,16,true);std::println!("RBF08H_PHASE_FINISH {:?}",out.1);}
}
#[test]
fn independent_host_frames_twelve_sources_two_loan_composition_and_strict_bounds() {
    let ordinary=reference::model();let phase=phase_reference::model();let leaf=cost::inputs();
    for (a,e) in [cost::std_split(),cost::split_cost(&leaf),cost::scratch_cost(&leaf),cost::run_cost(&leaf),cost::round3(&[Some(0);14]),cost::compute(&leaf)].into_iter().zip(ordinary) {assert_eq!(a.map(u128::from),Some(e));}
    for (a,e) in phase_cost::parents(&leaf).into_iter().chain([phase_cost::round2(&[Some(0);14]),phase_cost::compute(&leaf)]).zip(phase) {assert_eq!(a.map(u128::from),Some(e));}
    const C:Option<u64>=cost::static_control();const CP:Option<u64>=phase_cost::static_control();assert_eq!(C.map(u128::from),Some(ordinary[5]));assert_eq!(CP.map(u128::from),Some(phase[7]));
    for i in 0..12 {let mut l=cost::inputs();match i {0=>l.error=None,1=>l.observe=None,2=>l.len=None,3=>l.numeric=None,4=>l.gcd=None,5=>l.loan=None,6=>l.to_u64=None,7=>l.binary=None,8=>l.layout_new=None,9=>l.layout_capacity=None,10=>l.layout_allocation=None,11=>l.query03b=None,_=>unreachable!()}assert_eq!(cost::compute(&l),None);assert_eq!(phase_cost::compute(&l),None);}
    macro_rules! strict {($m:ident,$f:ident,$n:expr)=>{{for i in 0..$n {let mut c=[Some(1000);$n];c[i]=None;assert_eq!($m::$f(&c),None);}assert_eq!($m::$f(&[Some(u64::MAX);$n]),None);}};}
    strict!(cost,split,4);strict!(cost,scratch,7);strict!(cost,run,9);strict!(cost,round3,14);strict!(phase_cost,fill_g,4);strict!(phase_cost,fill_scratch,4);strict!(phase_cost,initial_copy,8);strict!(phase_cost,rotation,8);strict!(phase_cost,final_copy,8);strict!(phase_cost,finish,8);strict!(phase_cost,round2,14);
    let extra=core::mem::size_of::<cosmos_memory::LoanBuffer<'_,u32>>() as u64;let m=cosmos_runtime::two_buffer_control_cost::<u32>().unwrap();let k=cosmos_runtime::resource_entry_control_cost::<u32>().unwrap();let m2=cosmos_foundation::checked::checked_add(m,extra).unwrap();assert_eq!(u128::from(m2),(u128::from(m)+u128::from(extra)));assert_eq!(u128::from(m2.max(k)),reference::runtime2());assert_eq!(cosmos_foundation::checked::checked_add(u64::MAX,extra),None);
    let capacity=crate::NaturalCapacity::for_max_bits(33).unwrap();let mut bad=[9;5];code(split::split_scratch(&mut bad,&capacity),ErrorCode::InternalInvariantViolation);assert_eq!(bad,[9;5]);let mut bad=[9;7];code(split::split_scratch(&mut bad,&capacity),ErrorCode::InternalInvariantViolation);assert_eq!(bad,[9;7]);
    std::println!("RBF08H_HOST_COST std_split_split_scratch_run_round_static={ordinary:?} phase_fillg_fills_initial_rotation_final_finish_round_static={phase:?} M={m} loan_extra={extra} M2={m2} K={k} Runtime2={} E={} E_phase={}",reference::runtime2(),ordinary[5]+reference::runtime2(),phase[7]+reference::runtime2());
}
