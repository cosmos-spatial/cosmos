//! 单 owner 完整消费者及真实阶段驱动；断言/日志在被测调用之外。
//! 阶段持有量的支配：三输入/N/容量/layout/ledger在H_round；owner/Loan/
//! fill及output在H_run；next/carry/used/max_bits/子借用/R(bool)/R(N)在H_add。
//! 阶段代码替代H_add的编排位置，不叠加第二套进度；实际子调用再计自身H。

mod host;
mod run;
mod cost;
mod reference;

use core::{cmp::Ordering,mem::size_of};
use cosmos_foundation::{CancellationState,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerState,two_buffer_control_cost,resource_entry_control_cost};
use crate::{NaturalCapacity,natural_from_canonical_limbs,natural_add_capacity,add_step::add_step,add_finish::finish_add};
use crate::contract::resource::{finish::finish,cost as completion};
use self::{host::{add_round_trip,Out},run::run_owned};

fn code<T>(result:Result<T>,expected:ErrorCode) {
    match result {Err(error)=>{assert_eq!(error.code,expected);assert_eq!(error.stage,None);assert_eq!(error.input_index,None);},Ok(_)=>panic!("预期错误却成功")}
}
fn sealed(out:&Out) {
    assert_eq!(out.1.state,LedgerState::Sealed);assert_eq!(out.1.used,out.1.exit);assert_eq!(out.1.pending,0);
}

// 仅阶段前准备；返回 tuple 在被测阶段前已解构，未跨调用留存。
// 三个N与capacity/布局/账目分别占H_round原槽；E引用独立u128模型，不自算生产expected。
fn phase_ledger(left:&[u32],right:&[u32],expected:&[u32],state:&CancellationState)->(ResourceLedger,NaturalCapacity,BufferLayout<u32>) {
    let a=natural_from_canonical_limbs(left,state.token()).unwrap();let b=natural_from_canonical_limbs(right,state.token()).unwrap();
    let capacity=natural_add_capacity(&a,&b).unwrap();let layout=capacity.allocation_layout();
    let borrowed=((left.len()+right.len()+expected.len())*size_of::<u32>()+size_of::<CancellationState>()) as u64;
    let control=u64::try_from(reference::model()[3]).unwrap()+two_buffer_control_cost::<u32>().unwrap().max(resource_entry_control_cost::<u32>().unwrap());
    let limit=borrowed+control+layout.allocation_bytes();
    (ResourceLedger::new(borrowed,control,limit,limit).unwrap(),capacity,layout)
}

#[test]
fn complete_small_zero_and_257_carry_hosts_keep_full_capacity_until_release() {
    let left=[u32::MAX];let right=[1];let expected=[0,1];let state=CancellationState::new();
    let small=add_round_trip(&left,&right,&expected,&state,0).unwrap();
    assert_eq!(small.0,Ok(Ordering::Equal));sealed(&small);assert_eq!(small.1.high_water,small.1.limit);
    assert_eq!(small.1.borrowed,((left.len()+right.len()+expected.len())*4+size_of::<CancellationState>()) as u64);
    assert_eq!(small.1.limit,small.1.borrowed+small.1.exit+8);assert_eq!(small.1.reserved,small.1.limit);
    let state=CancellationState::new();let empty=add_round_trip(&[],&[],&[],&state,0).unwrap();
    assert_eq!(empty.0,Ok(Ordering::Equal));sealed(&empty);assert_eq!(empty.1.borrowed,size_of::<CancellationState>() as u64);
    assert_eq!(empty.1.limit,empty.1.borrowed+empty.1.exit+4);assert_eq!(empty.1.high_water,empty.1.limit);
    let left=[u32::MAX;257];let right=[1];let mut expected=[0;258];expected[257]=1;let state=CancellationState::new();
    let long=add_round_trip(&left,&right,&expected,&state,0).unwrap();
    assert_eq!(long.0,Ok(Ordering::Equal));sealed(&long);assert_eq!(long.1.high_water,long.1.limit);
    assert_eq!(long.1.borrowed,((257+1+258)*4+size_of::<CancellationState>()) as u64);
    assert_eq!(long.1.limit,long.1.borrowed+long.1.exit+258*4);assert_eq!(left,[u32::MAX;257]);assert_eq!(right,[1]);
    std::println!("RBF08C_RESOURCE small={:?} zero={:?} long257={:?}",small.1,empty.1,long.1);
}

#[test]
fn shortfalls_and_all_outer_input_failures_do_not_forge_snapshots() {
    let left=[u32::MAX];let right=[1];let expected=[0,1];let state=CancellationState::new();
    let short=add_round_trip(&left,&right,&expected,&state,1).unwrap();code(short.0,ErrorCode::BudgetExceeded);sealed(&short);
    assert_eq!(short.1.high_water,short.1.borrowed+short.1.exit);assert_eq!(short.1.reserved,short.1.limit-1);
    let all_d=add_round_trip(&left,&right,&expected,&state,8).unwrap();code(all_d.0,ErrorCode::BudgetExceeded);sealed(&all_d);
    assert_eq!(all_d.1.high_water,all_d.1.borrowed+all_d.1.exit);
    code(add_round_trip(&left,&right,&expected,&state,9),ErrorCode::BudgetExceeded);
    code(add_round_trip(&left,&right,&expected,&state,short.1.limit+1),ErrorCode::RepresentationCapacityExceeded);
    code(add_round_trip(&[1,0],&right,&expected,&state,0),ErrorCode::InternalInvariantViolation);
    code(add_round_trip(&left,&[0],&expected,&state,0),ErrorCode::InternalInvariantViolation);
    code(add_round_trip(&left,&right,&[0],&state,0),ErrorCode::InternalInvariantViolation);
    state.request_cancel();code(add_round_trip(&left,&right,&expected,&state,u64::MAX),ErrorCode::Cancelled);
    assert_eq!(left,[u32::MAX]);assert_eq!(right,[1]);assert_eq!(expected,[0,1]);
    std::println!("RBF08C_RESOURCE_SHORTFALL1 {:?}",short.1);
}

#[test]
fn real_initialization_cancellation_preserves_prefix_then_releases_owner() {
    let left=[u32::MAX;257];let right=[1];let mut expected=[0;258];expected[257]=1;let state=CancellationState::new();
    let (ledger,capacity,layout)=phase_ledger(&left,&right,&expected,&state);
    let business={
        let allocated=BudgetedBuffer::<u32,Building>::try_allocate(&ledger,layout);
        let mut owner=allocated.unwrap();let owner_ref=&mut owner;let mut loan=owner_ref.loan();
        let target=capacity.limb_capacity();
        let mut filled={let fill_loan=&mut loan;fill_loan.fill_to(256,0,state.token())};
        let mut filled_len={let read_loan=&loan;read_loan.len()};
        assert_eq!(filled,Ok(()));assert_eq!(filled_len,256);state.request_cancel();
        filled={let fill_loan=&mut loan;fill_loan.fill_to(target,0,state.token())};
        filled_len={let read_loan=&loan;read_loan.len()};assert_eq!(filled_len,256);
        match filled {Err(error)=>Err(error),Ok(())=>panic!("初始化取消后不得进入加法")}
    };
    let out=finish(&ledger,business,state.token());code(out.0,ErrorCode::Cancelled);sealed(&out);assert_eq!(out.1.high_water,out.1.limit);
}

#[test]
fn real_owner_step_cancellation_discards_partial_sum_without_compare() {
    let left=[u32::MAX;257];let right=[1];let mut expected=[0;258];expected[257]=1;let state=CancellationState::new();
    let (ledger,capacity,layout)=phase_ledger(&left,&right,&expected,&state);
    let left_value=natural_from_canonical_limbs(&left,state.token()).unwrap();let right_value=natural_from_canonical_limbs(&right,state.token()).unwrap();
    let business={
        let allocated=BudgetedBuffer::<u32,Building>::try_allocate(&ledger,layout);let mut owner=allocated.unwrap();
        let owner_ref=&mut owner;let mut loan=owner_ref.loan();let target=capacity.limb_capacity();
        let fill_loan=&mut loan;let filled=fill_loan.fill_to(target,0,state.token());assert_eq!(filled,Ok(()));
        let write_loan=&mut loan;let output=write_loan.as_mut_slice();
        let left_limbs=left_value.limbs();let right_limbs=right_value.limbs();
        let mut next=0_usize;let mut carry=0_u64;let mut used=0_usize;
        let mut stepped={
            let step_output=&mut *output;let next_ref=&mut next;let carry_ref=&mut carry;let used_ref=&mut used;
            add_step(left_limbs,right_limbs,step_output,next_ref,carry_ref,used_ref,state.token())
        };
        let finished=match stepped {Ok(finished)=>finished,Err(_)=>panic!("首次段应成功")};
        assert!(!finished);assert_eq!((next,carry,used),(256,1,0));state.request_cancel();
        stepped={
            let step_output=&mut *output;let next_ref=&mut next;let carry_ref=&mut carry;let used_ref=&mut used;
            add_step(left_limbs,right_limbs,step_output,next_ref,carry_ref,used_ref,state.token())
        };
        assert_eq!((next,carry,used),(256,1,0));
        match stepped {Err(error)=>Err(error),Ok(_)=>panic!("取消半成品不得形成或比较数值")}
    };
    let out=finish(&ledger,business,state.token());code(out.0,ErrorCode::Cancelled);sealed(&out);assert_eq!(out.1.high_water,out.1.limit);
}

#[test]
fn real_owner_completion_cancel_does_not_consume_written_final_carry() {
    let left=[u32::MAX];let right=[1];let expected=[0,1];let state=CancellationState::new();
    let (ledger,capacity,layout)=phase_ledger(&left,&right,&expected,&state);
    let left_value=natural_from_canonical_limbs(&left,state.token()).unwrap();let right_value=natural_from_canonical_limbs(&right,state.token()).unwrap();
    let business={
        let allocated=BudgetedBuffer::<u32,Building>::try_allocate(&ledger,layout);let mut owner=allocated.unwrap();
        let owner_ref=&mut owner;let mut loan=owner_ref.loan();let target=capacity.limb_capacity();
        let fill_loan=&mut loan;let filled=fill_loan.fill_to(target,0,state.token());assert_eq!(filled,Ok(()));
        let write_loan=&mut loan;let output=write_loan.as_mut_slice();
        let left_limbs=left_value.limbs();let right_limbs=right_value.limbs();
        let max_bits=capacity.max_bits();let mut next=0;let mut carry=0;let mut used=0;
        let stepped={
            let step_output=&mut *output;let next_ref=&mut next;let carry_ref=&mut carry;let used_ref=&mut used;
            add_step(left_limbs,right_limbs,step_output,next_ref,carry_ref,used_ref,state.token())
        };
        let finished=match stepped {Ok(finished)=>finished,Err(_)=>panic!("末算术段应成功")};
        assert!(finished);assert_eq!((next,carry,used),(1,1,0));state.request_cancel();
        let finish_output=output;let completed=finish_add(finish_output,next,carry,used,max_bits,state.token());
        match completed {Err(error)=>Err(error),Ok(_)=>panic!("完成取消后不得消费数值")}
    };
    let out=finish(&ledger,business,state.token());code(out.0,ErrorCode::Cancelled);sealed(&out);assert_eq!(out.1.high_water,out.1.limit);
}

#[test]
fn run_owned_success_is_released_before_final_cancellation() {
    let left=[5];let right=[7];let expected=[12];let state=CancellationState::new();
    let (ledger,capacity,layout)=phase_ledger(&left,&right,&expected,&state);
    let a=natural_from_canonical_limbs(&left,state.token()).unwrap();let b=natural_from_canonical_limbs(&right,state.token()).unwrap();let e=natural_from_canonical_limbs(&expected,state.token()).unwrap();
    let business=run_owned(&ledger,&a,&b,&e,&capacity,layout,state.token());assert_eq!(business,Ok(Ordering::Equal));
    assert_eq!(ledger.snapshot().used,ledger.snapshot().exit);assert_eq!(ledger.snapshot().pending,0);assert_eq!(ledger.snapshot().state,LedgerState::Open);
    state.request_cancel();let out=finish(&ledger,business,state.token());code(out.0,ErrorCode::Cancelled);sealed(&out);assert_eq!(out.1.high_water,out.1.limit);
}

#[test]
fn complete_host_frames_match_independent_reference_and_strict_loan_gate() {
    let expected=reference::model();let leaf=cost::inputs();let loan=leaf.loan.as_ref().unwrap();
    let run=cost::run(&[leaf.addition,leaf.numeric,Some(loan.fill),Some(loan.mut_slice),Some(loan.len),leaf.error]);
    let decide=completion::decide(leaf.observe);let finish=completion::finish(decide);
    for (actual,expected) in [run,decide,finish,cost::static_control()].into_iter().zip(expected) {assert_eq!(actual.map(u128::from),Some(expected));}
    for index in 0..10 {
        let mut leaf=cost::inputs();match index {0=>leaf.error=None,1=>leaf.observe=None,2=>leaf.len=None,3=>leaf.numeric=None,4=>leaf.addition=None,
            5=>leaf.loan=None,6=>leaf.to_u64=None,7=>leaf.binary=None,8=>leaf.allocation=None,9=>leaf.query03b=None,_=>unreachable!(),}
        assert_eq!(cost::compute(&leaf),None,"宿主来源={index}");
    }
    for index in 0..6 {let mut c=[Some(1000);6];c[index]=None;assert_eq!(cost::run(&c),None);}
    for index in 0..13 {let mut c=[Some(1000);13];c[index]=None;assert_eq!(cost::round(&c),None);}
    assert_eq!(cost::run(&[Some(u64::MAX);6]),None);assert_eq!(cost::round(&[Some(u64::MAX);13]),None);
    let runtime=two_buffer_control_cost::<u32>().unwrap().max(resource_entry_control_cost::<u32>().unwrap());
    std::println!("RBF08C_HOST_COST run_decide_finish_Cstatic={expected:?} M03B32={} K32={} E={} Out={} Ledger={} Loan={} Budgeted={} ResultOut={}",
        two_buffer_control_cost::<u32>().unwrap(),resource_entry_control_cost::<u32>().unwrap(),expected[3]+u128::from(runtime),
        size_of::<Out>(),size_of::<ResourceLedger>(),size_of::<cosmos_memory::LoanBuffer<'_,u32>>(),size_of::<BudgetedBuffer<'_,u32,Building>>(),size_of::<Result<Out>>());
}
