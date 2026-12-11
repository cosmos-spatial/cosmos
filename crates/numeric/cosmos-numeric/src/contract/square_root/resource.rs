//! 两真实owner完整预算、八阶段取消、C先释及源码对象独立费用验证。
mod host;mod run;mod scratch;mod split;mod cost;mod reference;mod phase_cost;mod phase_reference;mod phases;
use core::{cmp::Ordering,mem::size_of};
use cosmos_foundation::{CancellationState,ErrorCode,Result};
use cosmos_runtime::LedgerState;
use host::{sqrt_round_trip,after_run_cancel_round_trip,Out};
fn code<T>(r:Result<T>,c:ErrorCode) {match r {Err(e)=>{assert_eq!(e.code,c);assert_eq!((e.stage,e.input_index),(None,None));},Ok(_)=>panic!("预期错误")}}
fn snapshot(out:&Out,arrays:u64,dout:u64,dc:u64,peak:u64,phase:bool) {
    let control=if phase {phase_reference::model()[10]}else{reference::model()[5]};let runtime=reference::runtime();
    assert_eq!(u128::from(out.1.exit),control+runtime);assert_eq!(out.1.state,LedgerState::Sealed);assert_eq!((out.1.pending,out.1.used),(0,out.1.exit));
    assert_eq!(out.1.borrowed,arrays+size_of::<CancellationState>() as u64);assert_eq!(out.1.limit,out.1.borrowed+out.1.exit+dout+dc);assert_eq!(out.1.high_water,out.1.borrowed+out.1.exit+peak);
}
#[test]
fn actual_c_release_preserves_joint_results_zero_word_boundaries_and_long_used() {
    for (n,s,r,b,dout,dc) in [(&[][..],&[][..],&[][..],0,8,4),(&[1][..],&[1][..],&[][..],8,8,4),(&[15][..],&[3][..],&[6][..],12,8,4),(&[63][..],&[7][..],&[14][..],12,8,4),(&[1,u32::MAX-1][..],&[u32::MAX][..],&[][..],12,12,8),(&[u32::MAX,u32::MAX][..],&[u32::MAX][..],&[u32::MAX-1,1][..],20,12,8),(&[0,0,1][..],&[0,1][..],&[][..],20,16,8)] {
        let state=CancellationState::new();let out=sqrt_round_trip(n,s,r,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));snapshot(&out,b,dout,dc,dout+dc,false);assert_eq!(out.1.reserved,out.1.limit);std::println!("RBF08I_NORMAL n={n:?} {:?}",out.1);
    }
    let mut n=[0;513];n[0]=4;n[256]=u32::MAX-7;n[257..512].fill(u32::MAX);n[512]=15;let mut s=[u32::MAX;257];s[256]=3;let r=[3];let state=CancellationState::new();
    let out=sqrt_round_trip(&n,&s,&r,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));snapshot(&out,3084,2056,1028,3084,false);std::println!("RBF08I_LONG {:?}",out.1);
}
#[test]
fn n63_budget_distinguishes_output_and_c_allocation_and_preserves_late_error() {
    for (shortfall,peak) in [(1,8),(4,8),(5,0)] {let state=CancellationState::new();let out=sqrt_round_trip(&[63],&[7],&[14],&state,shortfall).unwrap();code(out.0,ErrorCode::BudgetExceeded);snapshot(&out,12,8,4,peak,false);assert_eq!(out.1.reserved,out.1.limit-shortfall);std::println!("RBF08I_BUDGET shortfall={shortfall} {:?}",out.1);}
    {let state=CancellationState::new();code(sqrt_round_trip(&[63],&[7],&[14],&state,13),ErrorCode::BudgetExceeded);}
    {let state=CancellationState::new();code(sqrt_round_trip(&[63],&[7],&[14],&state,u64::MAX),ErrorCode::RepresentationCapacityExceeded);}
    {let state=CancellationState::new();let out=after_run_cancel_round_trip(&[63],&[7],&[14],&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,12,8,4,12,false);std::println!("RBF08I_LATE_SUCCESS {:?}",out.1);}
    {let state=CancellationState::new();let out=after_run_cancel_round_trip(&[63],&[7],&[14],&state,1).unwrap();code(out.0,ErrorCode::BudgetExceeded);snapshot(&out,12,8,4,8,false);std::println!("RBF08I_LATE_ERROR {:?}",out.1);}
}
#[test]
fn eight_actual_cancellation_stages_retain_full_storage_until_real_release() {
    let mut n=[0;513];n[512]=1;
    {let state=CancellationState::new();let out=phases::fill_round_trip(&n,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,2052,2056,1028,3084,true);std::println!("RBF08I_PHASE_FILL {:?}",out.1);}
    {let state=CancellationState::new();let out=phases::clear_round_trip(&n,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,2052,2056,1028,3084,true);std::println!("RBF08I_PHASE_CLEAR {:?}",out.1);}
    let mut seed=[0;513];seed[0]=1;seed[256]=u32::MAX-3;seed[257..512].fill(u32::MAX);seed[512]=3;n[0]=4;n[256]=u32::MAX-15;n[257..512].fill(u32::MAX);n[512]=15;
    {let state=CancellationState::new();let out=phases::threshold_round_trip(&n,&seed,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,4104,2056,1028,3084,true);std::println!("RBF08I_PHASE_THRESHOLD {:?}",out.1);}
    seed.fill(u32::MAX);seed[512]=3;n.fill(u32::MAX);n[512]=15;
    {let state=CancellationState::new();let out=phases::shift2_round_trip(&n,&seed,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,4104,2056,1028,3084,true);std::println!("RBF08I_PHASE_SHIFT2 {:?}",out.1);}
    seed.fill(0);seed[256]=1;seed[512]=1;n.fill(0);n[0]=1;n[256]=4;n[512]=4;
    {let state=CancellationState::new();let out=phases::compare_round_trip(&n,&seed,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,4104,2056,1028,3084,true);std::println!("RBF08I_PHASE_COMPARE {:?}",out.1);}
    seed.fill(0);seed[0]=1;seed[256]=u32::MAX-1;seed[257..512].fill(u32::MAX);seed[512]=3;n.fill(0);n[0]=4;n[256]=u32::MAX-7;n[257..512].fill(u32::MAX);n[512]=15;
    {let state=CancellationState::new();let out=phases::sub_round_trip(&n,&seed,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,4104,2056,1028,3084,true);std::println!("RBF08I_PHASE_SUB {:?}",out.1);}
    seed.fill(u32::MAX);seed[512]=3;n.fill(u32::MAX);n[0]=u32::MAX-3;n[512]=15;
    {let state=CancellationState::new();let out=phases::root_shift_round_trip(&n,&seed,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,4104,2056,1028,3084,true);std::println!("RBF08I_PHASE_ROOT_SHIFT {:?}",out.1);}
    {let state=CancellationState::new();let out=phases::finish_round_trip(&[63],&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,4,8,4,12,true);std::println!("RBF08I_PHASE_FINISH {:?}",out.1);}
}
#[test]
fn independent_full_host_frames_sources_and_actual_single_loan_runtime_segments() {
    let normal=reference::model();let phase=phase_reference::model();let leaf=cost::inputs();
    for (a,e) in [cost::std_split(),cost::split_cost(&leaf),cost::scratch_cost(&leaf),cost::run_cost(&leaf),cost::round3(&[Some(0);14]),cost::compute(&leaf)].into_iter().zip(normal) {assert_eq!(a.map(u128::from),Some(e));}
    for (a,e) in phase_cost::parents(&leaf).into_iter().chain([phase_cost::round1(&[Some(0);14]),phase_cost::round2(&[Some(0);14]),phase_cost::compute(&leaf)]).zip(phase) {assert_eq!(a.map(u128::from),Some(e));}
    const C:Option<u64>=cost::static_control();const CP:Option<u64>=phase_cost::static_control();assert_eq!(C.map(u128::from),Some(normal[5]));assert_eq!(CP.map(u128::from),Some(phase[10]));
    for i in 0..12 {let mut l=cost::inputs();match i {0=>l.error=None,1=>l.observe=None,2=>l.len=None,3=>l.numeric=None,4=>l.sqrt=None,5=>l.loan=None,6=>l.to_u64=None,7=>l.binary=None,8=>l.allocation=None,9=>l.query03b=None,10=>l.layout_for=None,11=>l.layout_cap=None,_=>unreachable!()}assert_eq!(cost::compute(&l),None);assert_eq!(phase_cost::compute(&l),None);}
    macro_rules! strict {($m:ident,$f:ident,$n:expr)=>{{for i in 0..$n {let mut c=[Some(1000);$n];c[i]=None;assert_eq!($m::$f(&c),None);}assert_eq!($m::$f(&[Some(u64::MAX);$n]),None);}};}
    strict!(cost,split,4);strict!(cost,scratch,6);strict!(cost,run,10);strict!(cost,round3,14);strict!(phase_cost,fill,6);strict!(phase_cost,clear,7);strict!(phase_cost,threshold_phase,7);strict!(phase_cost,shift2_phase,7);strict!(phase_cost,compare_phase,7);strict!(phase_cost,sub_phase,7);strict!(phase_cost,root_phase,7);strict!(phase_cost,finish,7);strict!(phase_cost,round1,14);strict!(phase_cost,round2,14);
    let m=cosmos_runtime::two_buffer_control_cost::<u32>().unwrap();let k=cosmos_runtime::resource_entry_control_cost::<u32>().unwrap();assert_eq!(u128::from(m.max(k)),reference::runtime());
    let c=crate::NaturalCapacity::for_max_bits(33).unwrap();let mut short=[9;1];code(split::split_sqrt_outputs(&mut short,&c,&c),ErrorCode::InternalInvariantViolation);assert_eq!(short,[9;1]);let mut wrong=[9;5];code(split::split_sqrt_outputs(&mut wrong,&c,&c),ErrorCode::InternalInvariantViolation);assert_eq!(wrong,[9;5]);
    std::println!("RBF08I_HOST_COST std_split_split_scratch_run_round3_static={normal:?} phases_fill_clear_threshold_shift2_compare_sub_root_finish_round1_round2_static={phase:?} M={m} K={k} Runtime={} E={} E_phase={}",reference::runtime(),normal[5]+reference::runtime(),phase[10]+reference::runtime());
}
