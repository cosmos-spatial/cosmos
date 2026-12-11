//! 完整单输出消费者及两类宿主报价；阶段保留槽另在phases驱动。

mod host;
mod run;
mod cost;
mod reference;
mod phases;

use core::{cmp::Ordering,mem::size_of};
use cosmos_foundation::{CancellationState,ErrorCode,Result};
use cosmos_runtime::{LedgerState,two_buffer_control_cost,resource_entry_control_cost};
use crate::contract::resource::cost as completion;
use self::host::{sub_round_trip,Out};

pub(super) fn code<T>(result:Result<T>,expected:ErrorCode) {
    match result {Err(error)=>{assert_eq!(error.code,expected);assert_eq!(error.stage,None);assert_eq!(error.input_index,None);},Ok(_)=>panic!("预期错误却成功")}
}
pub(super) fn sealed(out:&Out) {
    assert_eq!(out.1.state,LedgerState::Sealed);assert_eq!(out.1.used,out.1.exit);assert_eq!(out.1.pending,0);
}

#[test]
fn complete_small_zero_and_257_borrow_hosts_keep_full_capacity_until_release() {
    let left=[0,0,1];let right=[1,u32::MAX];let expected=[u32::MAX];let state=CancellationState::new();
    let small=sub_round_trip(&left,&right,&expected,&state,0).unwrap();
    assert_eq!(small.0,Ok(Ordering::Equal));sealed(&small);assert_eq!(small.1.high_water,small.1.limit);
    assert_eq!(small.1.borrowed,((left.len()+right.len()+expected.len())*4+size_of::<CancellationState>()) as u64);
    assert_eq!(small.1.limit,small.1.borrowed+small.1.exit+12);assert_eq!(small.1.reserved,small.1.limit);
    let state=CancellationState::new();let empty=sub_round_trip(&[],&[],&[],&state,0).unwrap();
    assert_eq!(empty.0,Ok(Ordering::Equal));sealed(&empty);assert_eq!(empty.1.borrowed,size_of::<CancellationState>() as u64);
    assert_eq!(empty.1.limit,empty.1.borrowed+empty.1.exit+4);assert_eq!(empty.1.high_water,empty.1.limit);
    let mut left=[0_u32;257];left[256]=1;let right=[1];let expected=[u32::MAX;256];let state=CancellationState::new();
    let long=sub_round_trip(&left,&right,&expected,&state,0).unwrap();
    assert_eq!(long.0,Ok(Ordering::Equal));sealed(&long);assert_eq!(long.1.high_water,long.1.limit);
    assert_eq!(long.1.borrowed,((257+1+256)*4+size_of::<CancellationState>()) as u64);
    assert_eq!(long.1.limit,long.1.borrowed+long.1.exit+257*4);assert_eq!(left[256],1);assert!(left[..256].iter().all(|&x|x==0));
    assert_eq!(right,[1]);assert_eq!(expected,[u32::MAX;256]);
    std::println!("RBF08D_RESOURCE small={:?} zero={:?} long257={:?}",small.1,empty.1,long.1);
}

#[test]
fn negative_difference_releases_real_owner_and_preserves_business_error() {
    let left=[1];let right=[2];let expected=[];let state=CancellationState::new();
    let negative=sub_round_trip(&left,&right,&expected,&state,0).unwrap();
    code(negative.0,ErrorCode::InternalInvariantViolation);sealed(&negative);
    assert_eq!(negative.1.high_water,negative.1.limit);assert_eq!(negative.1.limit,negative.1.borrowed+negative.1.exit+4);
    assert_eq!(left,[1]);assert_eq!(right,[2]);
    std::println!("RBF08D_RESOURCE_NEGATIVE {:?}",negative.1);
}

#[test]
fn shortfalls_and_outer_preparation_failures_do_not_forge_snapshots() {
    let left=[0,1];let right=[1];let expected=[u32::MAX];let state=CancellationState::new();
    let short=sub_round_trip(&left,&right,&expected,&state,1).unwrap();code(short.0,ErrorCode::BudgetExceeded);sealed(&short);
    assert_eq!(short.1.high_water,short.1.borrowed+short.1.exit);assert_eq!(short.1.reserved,short.1.limit-1);
    code(sub_round_trip(&left,&right,&expected,&state,9),ErrorCode::BudgetExceeded);
    code(sub_round_trip(&left,&right,&expected,&state,short.1.limit+1),ErrorCode::RepresentationCapacityExceeded);
    code(sub_round_trip(&[1,0],&right,&expected,&state,0),ErrorCode::InternalInvariantViolation);
    state.request_cancel();code(sub_round_trip(&left,&right,&expected,&state,u64::MAX),ErrorCode::Cancelled);
    assert_eq!(left,[0,1]);assert_eq!(right,[1]);assert_eq!(expected,[u32::MAX]);
    std::println!("RBF08D_RESOURCE_SHORTFALL1 {:?}",short.1);
}

#[test]
fn ordinary_and_phase_frames_match_independent_reference_and_strict_loan_source() {
    let expected=reference::model();let leaf=cost::inputs();let loan=leaf.loan.as_ref().unwrap();
    let children=[leaf.subtraction,leaf.numeric,Some(loan.fill),Some(loan.mut_slice),Some(loan.len),leaf.error];
    let run=cost::run(&children);let decide=completion::decide(leaf.observe);let finish=completion::finish(decide);
    let fill=cost::phase_fill(&[leaf.numeric,Some(loan.fill),Some(loan.len),leaf.error]);
    let step=cost::phase_step(&children);let phase_finish=cost::phase_finish(&children);
    for (actual,expected) in [run,decide,finish,cost::compute(&leaf),fill,step,phase_finish,cost::compute_phase(&leaf)].into_iter().zip(expected) {
        assert_eq!(actual.map(u128::from),Some(expected));
    }
    const ORDINARY:Option<u64>=cost::static_control();const PHASE:Option<u64>=cost::phase_static_control();
    assert_eq!(ORDINARY.map(u128::from),Some(expected[3]));assert_eq!(PHASE.map(u128::from),Some(expected[7]));
    for index in 0..10 {
        let mut leaf=cost::inputs();
        match index {0=>leaf.error=None,1=>leaf.observe=None,2=>leaf.len=None,3=>leaf.numeric=None,4=>leaf.subtraction=None,
            5=>leaf.loan=None,6=>leaf.to_u64=None,7=>leaf.binary=None,8=>leaf.allocation=None,9=>leaf.query03b=None,_=>unreachable!()}
        assert_eq!(cost::compute(&leaf),None);assert_eq!(cost::compute_phase(&leaf),None);
    }
    for index in 0..6 {
        let mut children=[Some(1000);6];children[index]=None;
        assert_eq!(cost::run(&children),None);assert_eq!(cost::phase_step(&children),None);assert_eq!(cost::phase_finish(&children),None);
    }
    for index in 0..4 {let mut children=[Some(1000);4];children[index]=None;assert_eq!(cost::phase_fill(&children),None);}
    for index in 0..13 {let mut children=[Some(1000);13];children[index]=None;assert_eq!(cost::round(&children),None);}
    assert_eq!(cost::run(&[Some(u64::MAX);6]),None);assert_eq!(cost::round(&[Some(u64::MAX);13]),None);
    assert_eq!(cost::phase_fill(&[Some(u64::MAX);4]),None);assert_eq!(cost::phase_step(&[Some(u64::MAX);6]),None);assert_eq!(cost::phase_finish(&[Some(u64::MAX);6]),None);
    let runtime=two_buffer_control_cost::<u32>().unwrap().max(resource_entry_control_cost::<u32>().unwrap());
    std::println!("RBF08D_HOST_COST run_decide_finish_round_fill_step_phasefinish_phasestatic={expected:?} runtime={runtime} E={} E_phase={}",expected[3]+u128::from(runtime),expected[7]+u128::from(runtime));
}
