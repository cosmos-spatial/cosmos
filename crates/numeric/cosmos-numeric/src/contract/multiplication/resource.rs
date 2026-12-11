//! 真正单owner/完整D、预算、取消和独立宿主费用的必要消费者。
mod host;mod run;mod cost;mod reference;mod phase_cost;mod phase_reference;mod phases;
use core::{cmp::Ordering,mem::size_of};
use cosmos_foundation::{CancellationState,ErrorCode,Result};
use cosmos_runtime::{LedgerState,two_buffer_control_cost,resource_entry_control_cost};
use host::{mul_round_trip,after_run_cancel_round_trip,Out};

fn code<T>(result:Result<T>,expected:ErrorCode) {
    match result {Err(error)=>{assert_eq!(error.code,expected);assert_eq!(error.stage,None);assert_eq!(error.input_index,None);},Ok(_)=>panic!("预期错误却成功")}
}
fn checked_snapshot(out:&Out,array_bytes:u64,payload:u64,acquired:bool,phase:bool) {
    // 业务与owner均已结束；驱动另按独立参考核实际E，不用新生产总价作expected。
    let expected=if phase {phase_reference::model()[5]}else{reference::model()[2]};
    let runtime=u128::from(two_buffer_control_cost::<u32>().unwrap().max(resource_entry_control_cost::<u32>().unwrap()));
    assert_eq!(u128::from(out.1.exit),expected+runtime);
    assert_eq!(out.1.state,LedgerState::Sealed);assert_eq!(out.1.used,out.1.exit);assert_eq!(out.1.pending,0);
    assert_eq!(out.1.borrowed,array_bytes+size_of::<CancellationState>() as u64);
    assert_eq!(out.1.limit,out.1.borrowed+out.1.exit+payload);
    assert_eq!(out.1.high_water,if acquired {out.1.limit}else{out.1.borrowed+out.1.exit});
}
#[test]
fn exact_products_zero_and_257_word_host_keep_complete_owner_until_release() {
    {
        let left=[1];let right=[1];let expected=[1];let state=CancellationState::new();
        let out=mul_round_trip(&left,&right,&expected,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));checked_snapshot(&out,12,4,true,false);assert_eq!(out.1.reserved,out.1.limit);
        assert_eq!((left,right,expected),([1],[1],[1]));std::println!("RBF08F_ORDINARY_ONE D=4 {:?}",out.1);
    }
    {
        let left=[1];let right=[0x8000_0000];let expected=[0x8000_0000];let state=CancellationState::new();
        let out=mul_round_trip(&left,&right,&expected,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));checked_snapshot(&out,12,8,true,false);
        assert_eq!((left,right,expected),([1],[0x8000_0000],[0x8000_0000]));std::println!("RBF08F_ORDINARY_SHORT_USED D=8 {:?}",out.1);
    }
    {
        let right=[1];let state=CancellationState::new();let out=mul_round_trip(&[],&right,&[],&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));checked_snapshot(&out,4,4,true,false);assert_eq!(right,[1]);
        std::println!("RBF08F_ORDINARY_ZERO D=4 {:?}",out.1);
    }
    {
        let left=[u32::MAX];let right=[u32::MAX];let expected=[1,0xffff_fffe];let state=CancellationState::new();
        let out=mul_round_trip(&left,&right,&expected,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));checked_snapshot(&out,16,8,true,false);
        assert_eq!((left,right,expected),([u32::MAX],[u32::MAX],[1,0xffff_fffe]));std::println!("RBF08F_ORDINARY_MAX D=8 {:?}",out.1);
    }
    {
        let left=[u32::MAX];let right=[u32::MAX;257];let mut expected=[u32::MAX;258];expected[0]=1;expected[257]=0xffff_fffe;let state=CancellationState::new();
        let out=mul_round_trip(&left,&right,&expected,&state,0).unwrap();assert_eq!(out.0,Ok(Ordering::Equal));checked_snapshot(&out,2064,1032,true,false);
        assert_eq!(left,[u32::MAX]);assert_eq!(right,[u32::MAX;257]);assert_eq!(expected[0],1);assert!(expected[1..257].iter().all(|&x|x==u32::MAX));assert_eq!(expected[257],0xffff_fffe);
        std::println!("RBF08F_ORDINARY_257 D=1032 {:?}",out.1);
    }
}
#[test]
fn shortfall_and_outer_capacity_errors_keep_real_failure_identity() {
    {
        let left=[u32::MAX];let right=[u32::MAX];let expected=[1,0xffff_fffe];let state=CancellationState::new();
        let out=mul_round_trip(&left,&right,&expected,&state,1).unwrap();code(out.0,ErrorCode::BudgetExceeded);checked_snapshot(&out,16,8,false,false);assert_eq!(out.1.reserved,out.1.limit-1);std::println!("RBF08F_SHORT1 {:?}",out.1);
    }
    {
        let left=[u32::MAX];let right=[u32::MAX];let expected=[1,0xffff_fffe];let state=CancellationState::new();
        let out=mul_round_trip(&left,&right,&expected,&state,8).unwrap();code(out.0,ErrorCode::BudgetExceeded);checked_snapshot(&out,16,8,false,false);assert_eq!(out.1.reserved,out.1.limit-8);std::println!("RBF08F_SHORT_D {:?}",out.1);
    }
    {
        let left=[u32::MAX];let right=[u32::MAX];let expected=[1,0xffff_fffe];let state=CancellationState::new();
        code(mul_round_trip(&left,&right,&expected,&state,9),ErrorCode::BudgetExceeded);
    }
    {
        let left=[1];let right=[1];let expected=[1];let state=CancellationState::new();
        code(mul_round_trip(&left,&right,&expected,&state,u64::MAX),ErrorCode::RepresentationCapacityExceeded);
    }
}
#[test]
fn independent_ordinary_and_four_phase_costs_and_strict_loan_gate() {
    let ordinary=reference::model();let phase=phase_reference::model();let leaf=cost::inputs();let loan=leaf.loan.as_ref().unwrap();
    let children=[leaf.multiplication,leaf.numeric,Some(loan.fill),Some(loan.mut_slice),Some(loan.len),leaf.error];
    for (actual,expected) in [cost::run(&children),cost::round(&[Some(0);13]),cost::compute(&leaf)].into_iter().zip(ordinary) {assert_eq!(actual.map(u128::from),Some(expected));}
    for (actual,expected) in [phase_cost::fill(&[leaf.numeric,Some(loan.fill),Some(loan.len),leaf.error]),phase_cost::clear(&children),phase_cost::step(&children),phase_cost::finish(&children),phase_cost::round(&[Some(0);13]),phase_cost::compute(&leaf)].into_iter().zip(phase) {assert_eq!(actual.map(u128::from),Some(expected));}
    const ORDINARY:Option<u64>=cost::static_control();const PHASE:Option<u64>=phase_cost::static_control();assert_eq!(ORDINARY.map(u128::from),Some(ordinary[2]));assert_eq!(PHASE.map(u128::from),Some(phase[5]));
    for i in 0..10 {
        let mut leaf=cost::inputs();match i {0=>leaf.error=None,1=>leaf.observe=None,2=>leaf.len=None,3=>leaf.numeric=None,4=>leaf.multiplication=None,5=>leaf.loan=None,6=>leaf.to_u64=None,7=>leaf.binary=None,8=>leaf.allocation=None,9=>leaf.query03b=None,_=>unreachable!()}
        assert_eq!(cost::compute(&leaf),None);assert_eq!(phase_cost::compute(&leaf),None);
    }
    for i in 0..6 {let mut c=[Some(1000);6];c[i]=None;assert_eq!(cost::run(&c),None);assert_eq!(phase_cost::clear(&c),None);assert_eq!(phase_cost::step(&c),None);assert_eq!(phase_cost::finish(&c),None);}
    for i in 0..4 {let mut c=[Some(1000);4];c[i]=None;assert_eq!(phase_cost::fill(&c),None);}
    for i in 0..13 {let mut c=[Some(1000);13];c[i]=None;assert_eq!(cost::round(&c),None);assert_eq!(phase_cost::round(&c),None);}
    assert_eq!(cost::run(&[Some(u64::MAX);6]),None);assert_eq!(cost::round(&[Some(u64::MAX);13]),None);assert_eq!(phase_cost::round(&[Some(u64::MAX);13]),None);
    assert_eq!(phase_cost::fill(&[Some(u64::MAX);4]),None);assert_eq!(phase_cost::clear(&[Some(u64::MAX);6]),None);assert_eq!(phase_cost::step(&[Some(u64::MAX);6]),None);assert_eq!(phase_cost::finish(&[Some(u64::MAX);6]),None);
    let m=two_buffer_control_cost::<u32>().unwrap();let k=resource_entry_control_cost::<u32>().unwrap();let runtime=m.max(k);
    std::println!("RBF08F_HOST_COST ordinary_run_round_static={ordinary:?} phase_fill_clear_step_finish_round_static={phase:?} M={m} K={k} Runtime={runtime} E={} E_phase={}",ordinary[2]+u128::from(runtime),phase[5]+u128::from(runtime));
}
#[test]
fn initialization_and_dirty_clear_cancel_keep_full_owner_charge() {
    {
        let left=[u32::MAX];let right=[u32::MAX;257];let state=CancellationState::new();
        let out=phases::fill_round_trip(&left,&right,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);checked_snapshot(&out,1032,1032,true,true);assert_eq!(left,[u32::MAX]);assert_eq!(right,[u32::MAX;257]);std::println!("RBF08F_PHASE_FILL {:?}",out.1);
    }
    {
        let left=[u32::MAX];let right=[u32::MAX;257];let state=CancellationState::new();
        let out=phases::clear_round_trip(&left,&right,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);checked_snapshot(&out,1032,1032,true,true);assert_eq!(left,[u32::MAX]);assert_eq!(right,[u32::MAX;257]);std::println!("RBF08F_PHASE_CLEAR {:?}",out.1);
    }
}
#[test]
fn cell_tail_and_final_factory_cancel_never_deliver_a_mathematical_value() {
    {
        let left=[u32::MAX];let right=[u32::MAX;257];let state=CancellationState::new();
        let out=phases::step_round_trip(&left,&right,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);checked_snapshot(&out,1032,1032,true,true);assert_eq!(left,[u32::MAX]);assert_eq!(right,[u32::MAX;257]);std::println!("RBF08F_PHASE_CELL257 {:?}",out.1);
    }
    {
        let left=[u32::MAX];let right=[u32::MAX;256];let state=CancellationState::new();
        let out=phases::step_round_trip(&left,&right,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);checked_snapshot(&out,1028,1028,true,true);assert_eq!(left,[u32::MAX]);assert_eq!(right,[u32::MAX;256]);std::println!("RBF08F_PHASE_TAIL256 {:?}",out.1);
    }
    {
        let left=[u32::MAX];let right=[u32::MAX];let state=CancellationState::new();
        let out=phases::finish_round_trip(&left,&right,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);checked_snapshot(&out,8,8,true,true);assert_eq!(left,[u32::MAX]);assert_eq!(right,[u32::MAX]);std::println!("RBF08F_PHASE_FACTORY {:?}",out.1);
    }
}
#[test]
fn after_release_cancel_only_replaces_business_success() {
    {
        let left=[u32::MAX];let right=[u32::MAX];let expected=[1,0xffff_fffe];let state=CancellationState::new();
        let out=after_run_cancel_round_trip(&left,&right,&expected,&state,0).unwrap();code(out.0,ErrorCode::Cancelled);checked_snapshot(&out,16,8,true,false);std::println!("RBF08F_AFTER_RUN_CANCEL {:?}",out.1);
    }
    {
        let left=[u32::MAX];let right=[u32::MAX];let expected=[1,0xffff_fffe];let state=CancellationState::new();
        let out=after_run_cancel_round_trip(&left,&right,&expected,&state,1).unwrap();code(out.0,ErrorCode::BudgetExceeded);checked_snapshot(&out,16,8,false,false);std::println!("RBF08F_AFTER_RUN_ERROR {:?}",out.1);
    }
}
