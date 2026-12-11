//! 真单owner、预算、七阶段取消、释放/seal及独立费用验证。
mod host;mod run;mod split;mod cost;mod reference;mod phase_cost;mod phase_reference;mod phases;
use core::{cmp::Ordering,mem::size_of};
use cosmos_foundation::{CancellationState,ErrorCode,Result};
use cosmos_runtime::{LedgerState,two_buffer_control_cost,resource_entry_control_cost};
use host::{div_round_trip,after_run_cancel_round_trip,Out};
fn code<T>(r:Result<T>,c:ErrorCode) {match r {Err(e)=>{assert_eq!(e.code,c);assert_eq!((e.stage,e.input_index),(None,None));},Ok(_)=>panic!("预期错误却成功")}}
fn snapshot(out:&Out,arrays:u64,payload:u64,acquired:bool,phase:bool) {
let expected=if phase {phase_reference::model()[8]}else{reference::model()[4]};let runtime=u128::from(two_buffer_control_cost::<u32>().unwrap().max(resource_entry_control_cost::<u32>().unwrap()));
assert_eq!(u128::from(out.1.exit),expected+runtime);assert_eq!(out.1.state,LedgerState::Sealed);assert_eq!(out.1.used,out.1.exit);assert_eq!(out.1.pending,0);
assert_eq!(out.1.borrowed,arrays+size_of::<CancellationState>() as u64);assert_eq!(out.1.limit,out.1.borrowed+out.1.exit+payload);assert_eq!(out.1.high_water,if acquired {out.1.limit}else{out.1.borrowed+out.1.exit});
}
#[test]
fn ordinary_two_results_zero_multilimb_and_long_owner_are_exact() {
{let u=[1];let d=[1];let eq=[1];let er=[];let state=CancellationState::new();let out=div_round_trip(&u,&d,&eq,&er,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));snapshot(&out,12,8,true,false);assert_eq!(out.1.reserved,out.1.limit);assert_eq!((u,d,eq,er),([1],[1],[1],[]));std::println!("RBF08G_ORDINARY_ONE {:?}",out.1);}
{let u=[];let d=[1];let eq=[];let er=[];let state=CancellationState::new();let out=div_round_trip(&u,&d,&eq,&er,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));snapshot(&out,4,8,true,false);assert_eq!(out.1.reserved,out.1.limit);assert_eq!((u,d,eq,er),([],[1],[],[]));std::println!("RBF08G_ORDINARY_ZERO {:?}",out.1);}
{let u=[29];let d=[15];let eq=[1];let er=[14];let state=CancellationState::new();let out=div_round_trip(&u,&d,&eq,&er,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));snapshot(&out,16,8,true,false);assert_eq!(out.1.reserved,out.1.limit);assert_eq!((u,d,eq,er),([29],[15],[1],[14]));std::println!("RBF08G_ORDINARY_BITS {:?}",out.1);}
{let u=[0xffff_fffd,1];let d=[u32::MAX];let eq=[1];let er=[0xffff_fffe];let state=CancellationState::new();let out=div_round_trip(&u,&d,&eq,&er,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));snapshot(&out,20,16,true,false);assert_eq!(out.1.reserved,out.1.limit);assert_eq!((u,d,eq,er),([0xffff_fffd,1],[u32::MAX],[1],[0xffff_fffe]));std::println!("RBF08G_ORDINARY_WIDTH {:?}",out.1);}
{let u=[0,0,1];let d=[1,1];let eq=[u32::MAX];let er=[1];let state=CancellationState::new();let out=div_round_trip(&u,&d,&eq,&er,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));snapshot(&out,28,20,true,false);assert_eq!(out.1.reserved,out.1.limit);assert_eq!((u,d,eq,er),([0,0,1],[1,1],[u32::MAX],[1]));std::println!("RBF08G_ORDINARY_MULTI {:?}",out.1);}
{let mut u=[0;257];u[256]=1;let d=[u32::MAX;256];let eq=[1];let er=[1];let state=CancellationState::new();let out=div_round_trip(&u,&d,&eq,&er,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));snapshot(&out,2060,2056,true,false);assert_eq!(u[256],1);assert!(u[..256].iter().all(|&x|x==0));assert_eq!(d,[u32::MAX;256]);std::println!("RBF08G_ORDINARY_LONG {:?}",out.1);}
}
#[test]
fn budget_and_late_cancel_preserve_real_failure_priority() {
{let u=[1];let d=[1];let eq=[1];let er=[];let state=CancellationState::new();let out=div_round_trip(&u,&d,&eq,&er,&state,1).unwrap();code(out.0,ErrorCode::BudgetExceeded);snapshot(&out,12,8,false,false);assert_eq!(out.1.reserved,out.1.limit-1);std::println!("RBF08G_SHORT1 {:?}",out.1);}
{let u=[1];let d=[1];let eq=[1];let er=[];let state=CancellationState::new();let out=div_round_trip(&u,&d,&eq,&er,&state,8).unwrap();code(out.0,ErrorCode::BudgetExceeded);snapshot(&out,12,8,false,false);assert_eq!(out.1.reserved,out.1.limit-8);std::println!("RBF08G_SHORT8 {:?}",out.1);}
{let u=[1];let d=[1];let eq=[1];let er=[];let state=CancellationState::new();code(div_round_trip(&u,&d,&eq,&er,&state,9),ErrorCode::BudgetExceeded);}
{let u=[1];let d=[1];let eq=[1];let er=[];let state=CancellationState::new();code(div_round_trip(&u,&d,&eq,&er,&state,u64::MAX),ErrorCode::RepresentationCapacityExceeded);}
{let u=[1];let d=[1];let eq=[1];let er=[];let state=CancellationState::new();let out=after_run_cancel_round_trip(&u,&d,&eq,&er,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,12,8,true,false);std::println!("RBF08G_LATE_SUCCESS {:?}",out.1);}
{let u=[1];let d=[1];let eq=[1];let er=[];let state=CancellationState::new();let out=after_run_cancel_round_trip(&u,&d,&eq,&er,&state,1).unwrap();code(out.0,ErrorCode::BudgetExceeded);snapshot(&out,12,8,false,false);std::println!("RBF08G_LATE_ERROR {:?}",out.1);}
}
#[test]
fn seven_true_phase_cancellations_keep_complete_owner_until_release() {
{let u=[1];let mut d=[0;257];d[256]=1;let state=CancellationState::new();let out=phases::fill_round_trip(&u,&d,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,1032,1032,true,true);assert_eq!(u,[1]);assert_eq!(d[256],1);assert!(d[..256].iter().all(|&x|x==0));std::println!("RBF08G_PHASE_FILL {:?}",out.1);}
{let u=[1];let mut d=[0;257];d[256]=1;let state=CancellationState::new();let out=phases::clear_round_trip(&u,&d,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,1032,1032,true,true);assert_eq!(u,[1]);assert_eq!(d[256],1);assert!(d[..256].iter().all(|&x|x==0));std::println!("RBF08G_PHASE_CLEAR {:?}",out.1);}
{let u=[1];let mut d=[0;257];d[256]=1;let state=CancellationState::new();let out=phases::shift_round_trip(&u,&d,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,1032,1032,true,true);assert_eq!(u,[1]);assert_eq!(d[256],1);assert!(d[..256].iter().all(|&x|x==0));std::println!("RBF08G_PHASE_SHIFT {:?}",out.1);}
{let mut u=[u32::MAX;257];u[256]=0x7fff_ffff;let d=[u32::MAX;257];let state=CancellationState::new();let out=phases::compare_round_trip(&u,&d,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,2056,2060,true,true);assert_eq!(u[256],0x7fff_ffff);assert!(u[..256].iter().all(|&x|x==u32::MAX));assert_eq!(d,[u32::MAX;257]);std::println!("RBF08G_PHASE_COMPARE {:?}",out.1);}
{let mut u=[0;256];u[255]=0x8000_0000;let d=[u32::MAX;256];let state=CancellationState::new();let out=phases::sub_round_trip(&u,&d,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,2048,2052,true,true);assert_eq!(u[255],0x8000_0000);assert!(u[..255].iter().all(|&x|x==0));assert_eq!(d,[u32::MAX;256]);std::println!("RBF08G_PHASE_SUB {:?}",out.1);}
{let u=[1];let d=[1];let state=CancellationState::new();let out=phases::commit_round_trip(&u,&d,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,8,8,true,true);std::println!("RBF08G_PHASE_COMMIT {:?}",out.1);}
{let u=[0xffff_fffd,1];let d=[u32::MAX];let state=CancellationState::new();let out=phases::finish_round_trip(&u,&d,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);snapshot(&out,12,16,true,true);std::println!("RBF08G_PHASE_FINISH {:?}",out.1);}
}
#[test]
fn independent_ordinary_phase_costs_and_all_host_sources_are_strict() {
let ordinary=reference::model();let phase=phase_reference::model();let leaf=cost::inputs();let loan=leaf.loan.as_ref().unwrap();
let children=[leaf.division,leaf.numeric,Some(loan.fill),Some(loan.mut_slice),Some(loan.len),leaf.layout_cap,cost::split_cost(&leaf),leaf.error];
for (actual,expected) in [cost::std_split(&[]),cost::split_cost(&leaf),cost::run(&children),cost::round(&[Some(0);14]),cost::compute(&leaf)].into_iter().zip(ordinary) {assert_eq!(actual.map(u128::from),Some(expected));}
for (actual,expected) in phase_cost::parents(&leaf).into_iter().chain([phase_cost::round2(&[Some(0);14]),phase_cost::compute(&leaf)]).zip(phase) {assert_eq!(actual.map(u128::from),Some(expected));}
const C:Option<u64>=cost::static_control();const CP:Option<u64>=phase_cost::static_control();assert_eq!(C.map(u128::from),Some(ordinary[4]));assert_eq!(CP.map(u128::from),Some(phase[8]));
for i in 0..12 {let mut leaf=cost::inputs();match i {0=>leaf.error=None,1=>leaf.observe=None,2=>leaf.len=None,3=>leaf.numeric=None,4=>leaf.division=None,5=>leaf.loan=None,6=>leaf.to_u64=None,7=>leaf.binary=None,8=>leaf.allocation=None,9=>leaf.query03b=None,10=>leaf.layout_for=None,11=>leaf.layout_cap=None,_=>unreachable!()}assert_eq!(cost::compute(&leaf),None);assert_eq!(phase_cost::compute(&leaf),None);}
for i in 0..4 {let mut c=[Some(1000);4];c[i]=None;assert_eq!(cost::split(&c),None);}assert_eq!(cost::split(&[Some(u64::MAX);4]),None);
for i in 0..8 {let mut c=[Some(1000);8];c[i]=None;assert_eq!(cost::run(&c),None);}assert_eq!(cost::run(&[Some(u64::MAX);8]),None);
for i in 0..14 {let mut c=[Some(1000);14];c[i]=None;assert_eq!(cost::round(&c),None);}assert_eq!(cost::round(&[Some(u64::MAX);14]),None);
for i in 0..4 {let mut c=[Some(1000);4];c[i]=None;assert_eq!(phase_cost::fill(&c),None);}assert_eq!(phase_cost::fill(&[Some(u64::MAX);4]),None);
for i in 0..8 {let mut c=[Some(1000);8];c[i]=None;assert_eq!(phase_cost::clear(&c),None);}assert_eq!(phase_cost::clear(&[Some(u64::MAX);8]),None);
for i in 0..8 {let mut c=[Some(1000);8];c[i]=None;assert_eq!(phase_cost::shift(&c),None);}assert_eq!(phase_cost::shift(&[Some(u64::MAX);8]),None);
for i in 0..8 {let mut c=[Some(1000);8];c[i]=None;assert_eq!(phase_cost::compare(&c),None);}assert_eq!(phase_cost::compare(&[Some(u64::MAX);8]),None);
for i in 0..8 {let mut c=[Some(1000);8];c[i]=None;assert_eq!(phase_cost::sub(&c),None);}assert_eq!(phase_cost::sub(&[Some(u64::MAX);8]),None);
for i in 0..8 {let mut c=[Some(1000);8];c[i]=None;assert_eq!(phase_cost::commit(&c),None);}assert_eq!(phase_cost::commit(&[Some(u64::MAX);8]),None);
for i in 0..8 {let mut c=[Some(1000);8];c[i]=None;assert_eq!(phase_cost::finish(&c),None);}assert_eq!(phase_cost::finish(&[Some(u64::MAX);8]),None);
for i in 0..14 {let mut c=[Some(1000);14];c[i]=None;assert_eq!(phase_cost::round2(&c),None);}assert_eq!(phase_cost::round2(&[Some(u64::MAX);14]),None);
for i in 0..7 {let mut c=[Some(1000);7];c[i]=None;assert_eq!(crate::cost::arithmetic::frame(&[],&c),None);}
let m=two_buffer_control_cost::<u32>().unwrap();let k=resource_entry_control_cost::<u32>().unwrap();let runtime=m.max(k);std::println!("RBF08G_HOST_COST std_split_split_run_round_static={ordinary:?} phase_fill_clear_shift_compare_sub_commit_finish_round_static={phase:?} M={m} K={k} Runtime={runtime} E={} E_phase={}",ordinary[4]+u128::from(runtime),phase[8]+u128::from(runtime));
}
