//! 单真实输出消费者、完整普通/阶段独立报价及失败清理。

mod host;
mod run;
mod cost;
mod reference;
mod phases;
mod phase_cost;
mod phase_reference;

use core::{cmp::Ordering,mem::size_of};
use cosmos_foundation::{CancellationState,ErrorCode,Result};
use cosmos_runtime::{LedgerState,two_buffer_control_cost,resource_entry_control_cost};
use crate::contract::resource::cost as completion;
use self::host::{shl_round_trip,Out};

pub(super) fn code<T>(result:Result<T>,expected:ErrorCode) {
    match result {Err(error)=>{assert_eq!(error.code,expected);assert_eq!(error.stage,None);assert_eq!(error.input_index,None);},Ok(_)=>panic!("预期错误却成功")}
}
pub(super) fn sealed(out:&Out) {
    assert_eq!(out.1.state,LedgerState::Sealed);assert_eq!(out.1.used,out.1.exit);assert_eq!(out.1.pending,0);
}

#[test]
fn small_zero_and_two_cross_segment_hosts_keep_one_full_output_until_release() {
    {
        let value=[u32::MAX];let expected=[0x8000_0000,0x7fff_ffff];let state=CancellationState::new();
        let out=shl_round_trip(&value,31,&expected,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));sealed(&out);
        assert_eq!(out.1.borrowed,(3*4+size_of::<CancellationState>()) as u64);assert_eq!(out.1.limit,out.1.borrowed+out.1.exit+8);
        assert_eq!(out.1.high_water,out.1.limit);assert_eq!(out.1.reserved,out.1.limit);assert_eq!(value,[u32::MAX]);assert_eq!(expected,[0x8000_0000,0x7fff_ffff]);
        std::println!("RBF08E_RESOURCE_SMALL B={} D=8 E={} {:?}",out.1.borrowed,out.1.exit,out.1);
    }
    {
        let state=CancellationState::new();let out=shl_round_trip(&[],u64::MAX,&[],&state,0).unwrap();
        assert_eq!(out.0,Ok(Ordering::Equal));sealed(&out);assert_eq!(out.1.borrowed,size_of::<CancellationState>() as u64);
        assert_eq!(out.1.limit,out.1.borrowed+out.1.exit+4);assert_eq!(out.1.high_water,out.1.limit);
        std::println!("RBF08E_RESOURCE_ZERO B={} D=4 E={} {:?}",out.1.borrowed,out.1.exit,out.1);
    }
    {
        let value=[1];let mut expected=[0;258];expected[257]=1;let state=CancellationState::new();
        let out=shl_round_trip(&value,257*32,&expected,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));sealed(&out);
        assert_eq!(out.1.borrowed,(259*4+size_of::<CancellationState>()) as u64);assert_eq!(out.1.limit,out.1.borrowed+out.1.exit+1032);assert_eq!(out.1.high_water,out.1.limit);
        assert_eq!(value,[1]);assert!(expected[..257].iter().all(|&x|x==0));assert_eq!(expected[257],1);
        std::println!("RBF08E_RESOURCE_PREFIX257 B={} D=1032 E={} {:?}",out.1.borrowed,out.1.exit,out.1);
    }
    {
        let value=[u32::MAX;257];let mut expected=[u32::MAX;258];expected[0]=0xffff_fffe;expected[257]=1;let state=CancellationState::new();
        let out=shl_round_trip(&value,1,&expected,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));sealed(&out);
        assert_eq!(out.1.borrowed,(515*4+size_of::<CancellationState>()) as u64);assert_eq!(out.1.limit,out.1.borrowed+out.1.exit+1032);assert_eq!(out.1.high_water,out.1.limit);
        assert_eq!(value,[u32::MAX;257]);assert_eq!(expected[0],0xffff_fffe);assert!(expected[1..257].iter().all(|&x|x==u32::MAX));assert_eq!(expected[257],1);
        std::println!("RBF08E_RESOURCE_SOURCE257 B={} D=1032 E={} {:?}",out.1.borrowed,out.1.exit,out.1);
    }
}

#[test]
fn byte_shortfalls_and_outer_errors_do_not_forge_snapshot_or_widen_bit_permission() {
    let value=[u32::MAX];let expected=[0x8000_0000,0x7fff_ffff];let state=CancellationState::new();
    let short=shl_round_trip(&value,31,&expected,&state,1).unwrap();code(short.0,ErrorCode::BudgetExceeded);sealed(&short);
    assert_eq!(short.1.high_water,short.1.borrowed+short.1.exit);assert_eq!(short.1.reserved,short.1.limit-1);
    let all_payload=shl_round_trip(&value,31,&expected,&state,8).unwrap();code(all_payload.0,ErrorCode::BudgetExceeded);sealed(&all_payload);
    assert_eq!(all_payload.1.high_water,all_payload.1.borrowed+all_payload.1.exit);
    code(shl_round_trip(&value,31,&expected,&state,9),ErrorCode::BudgetExceeded);
    code(shl_round_trip(&value,31,&expected,&state,short.1.limit+1),ErrorCode::RepresentationCapacityExceeded);
    code(shl_round_trip(&[1,0],31,&expected,&state,0),ErrorCode::InternalInvariantViolation);
    code(shl_round_trip(&[1],u64::MAX,&expected,&state,0),ErrorCode::RepresentationCapacityExceeded);
    state.request_cancel();code(shl_round_trip(&value,u64::MAX,&expected,&state,u64::MAX),ErrorCode::Cancelled);
    assert_eq!(value,[u32::MAX]);assert_eq!(expected,[0x8000_0000,0x7fff_ffff]);
    std::println!("RBF08E_RESOURCE_SHORTFALL1 {:?} SHORTFALL_D {:?}",short.1,all_payload.1);
}

#[test]
fn ordinary_and_three_phase_frames_match_independent_u128_and_strict_loan_gate() {
    let ordinary=reference::model();let phase=phase_reference::model();let leaf=cost::inputs();let loan=leaf.loan.as_ref().unwrap();
    let children=[leaf.shl,leaf.numeric,Some(loan.fill),Some(loan.mut_slice),Some(loan.len),leaf.error];
    let run=cost::run(&children);let decide=completion::decide(leaf.observe);let finish=completion::finish(decide);
    for (actual,expected) in [run,decide,finish,cost::compute(&leaf)].into_iter().zip(ordinary) {assert_eq!(actual.map(u128::from),Some(expected));}
    for (actual,expected) in [phase_cost::fill(&[leaf.numeric,Some(loan.fill),Some(loan.len),leaf.error]),phase_cost::step(&children),phase_cost::finish(&children),phase_cost::compute(&leaf)].into_iter().zip(phase) {assert_eq!(actual.map(u128::from),Some(expected));}
    const ORDINARY:Option<u64>=cost::static_control();const PHASE:Option<u64>=phase_cost::static_control();
    assert_eq!(ORDINARY.map(u128::from),Some(ordinary[3]));assert_eq!(PHASE.map(u128::from),Some(phase[3]));
    for index in 0..10 {
        let mut leaf=cost::inputs();match index {0=>leaf.error=None,1=>leaf.observe=None,2=>leaf.len=None,3=>leaf.numeric=None,4=>leaf.shl=None,
            5=>leaf.loan=None,6=>leaf.to_u64=None,7=>leaf.binary=None,8=>leaf.allocation=None,9=>leaf.query03b=None,_=>unreachable!()}
        assert_eq!(cost::compute(&leaf),None);assert_eq!(phase_cost::compute(&leaf),None);
    }
    for index in 0..6 {let mut children=[Some(1000);6];children[index]=None;assert_eq!(cost::run(&children),None);assert_eq!(phase_cost::step(&children),None);assert_eq!(phase_cost::finish(&children),None);}
    for index in 0..4 {let mut children=[Some(1000);4];children[index]=None;assert_eq!(phase_cost::fill(&children),None);}
    for index in 0..13 {let mut children=[Some(1000);13];children[index]=None;assert_eq!(cost::round(&children),None);}
    assert_eq!(cost::run(&[Some(u64::MAX);6]),None);assert_eq!(cost::round(&[Some(u64::MAX);13]),None);
    assert_eq!(phase_cost::fill(&[Some(u64::MAX);4]),None);assert_eq!(phase_cost::step(&[Some(u64::MAX);6]),None);assert_eq!(phase_cost::finish(&[Some(u64::MAX);6]),None);
    let runtime=two_buffer_control_cost::<u32>().unwrap().max(resource_entry_control_cost::<u32>().unwrap());
    std::println!("RBF08E_HOST_COST run_decide_finish_static={ordinary:?} phase_fill_step_finish_static={phase:?} runtime={runtime} E={} E_phase={}",ordinary[3]+u128::from(runtime),phase[3]+u128::from(runtime));
}

#[test]
fn initialization_cancel_keeps_256_words_and_releases_full_1032_byte_owner() {
    let value=[1];let mut expected=[0;258];expected[257]=1;let state=CancellationState::new();
    let out=phases::fill_round_trip(&value,257*32,&expected,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);sealed(&out);
    assert_eq!(out.1.high_water,out.1.limit);assert_eq!(out.1.limit,out.1.borrowed+out.1.exit+1032);
    assert_eq!(out.1.exit,const {phase_cost::static_control()}.unwrap()+two_buffer_control_cost::<u32>().unwrap().max(resource_entry_control_cost::<u32>().unwrap()));
    assert_eq!(value,[1]);assert!(expected[..257].iter().all(|&x|x==0));assert_eq!(expected[257],1);
    std::println!("RBF08E_PHASE_FILL B={} D=1032 E_phase={} {:?}",out.1.borrowed,out.1.exit,out.1);
}

#[test]
fn zero_prefix_and_source_stage_cancel_never_finish_or_consume_partial_output() {
    {
        let value=[1];let mut expected=[0;258];expected[257]=1;let state=CancellationState::new();
        let out=phases::step_round_trip(&value,257*32,&expected,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);sealed(&out);
        assert_eq!(out.1.high_water,out.1.limit);assert_eq!(out.1.limit,out.1.borrowed+out.1.exit+1032);
        assert_eq!(value,[1]);assert!(expected[..257].iter().all(|&x|x==0));assert_eq!(expected[257],1);
        std::println!("RBF08E_PHASE_PREFIX257 {:?}",out.1);
    }
    {
        let value=[u32::MAX;257];let mut expected=[u32::MAX;258];expected[0]=0xffff_fffe;expected[257]=1;let state=CancellationState::new();
        let out=phases::step_round_trip(&value,1,&expected,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);sealed(&out);
        assert_eq!(out.1.high_water,out.1.limit);assert_eq!(out.1.limit,out.1.borrowed+out.1.exit+1032);assert_eq!(value,[u32::MAX;257]);
        assert_eq!(expected[0],0xffff_fffe);assert!(expected[1..257].iter().all(|&x|x==u32::MAX));assert_eq!(expected[257],1);
        std::println!("RBF08E_PHASE_SOURCE257 {:?}",out.1);
    }
}

#[test]
fn completion_cancel_with_multibit_carry_never_consumes_a_natural_ref() {
    let value=[u32::MAX];let expected=[0x8000_0000,0x7fff_ffff];let state=CancellationState::new();
    let out=phases::finish_round_trip(&value,31,&expected,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);sealed(&out);
    assert_eq!(out.1.high_water,out.1.limit);assert_eq!(out.1.limit,out.1.borrowed+out.1.exit+8);
    assert_eq!(value,[u32::MAX]);assert_eq!(expected,[0x8000_0000,0x7fff_ffff]);std::println!("RBF08E_PHASE_FINISH {:?}",out.1);
}

#[test]
fn released_success_observes_final_cancel_and_budget_error_keeps_its_identity() {
    let value=[u32::MAX];let expected=[0x8000_0000,0x7fff_ffff];
    {
        let state=CancellationState::new();let out=phases::after_run_cancel_round_trip(&value,31,&expected,&state,0).unwrap();
        code(out.0,ErrorCode::Cancelled);sealed(&out);assert_eq!(out.1.high_water,out.1.limit);std::println!("RBF08E_FINAL_CANCEL {:?}",out.1);
    }
    // 前一Out/快照/state全部结束，不跨第二次真实业务保留额外J。
    {
        let state=CancellationState::new();let out=phases::after_run_cancel_round_trip(&value,31,&expected,&state,1).unwrap();
        code(out.0,ErrorCode::BudgetExceeded);sealed(&out);assert_eq!(out.1.high_water,out.1.borrowed+out.1.exit);std::println!("RBF08E_FINAL_ERROR {:?}",out.1);
    }
    assert_eq!(value,[u32::MAX]);assert_eq!(expected,[0x8000_0000,0x7fff_ffff]);
}
