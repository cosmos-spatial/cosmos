//! 真实调用之间请求同state取消；保留槽使用独立H_phase及E_phase。
//! 准备/断言/请求/日志在被测调用段之外，不声称生产栈内部注入。

use core::{cmp::Ordering,mem::size_of};
use cosmos_foundation::CancellationState;
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerState,two_buffer_control_cost,resource_entry_control_cost};
use crate::{NaturalCapacity,natural_from_canonical_limbs,natural_sub_capacity,compare_natural,
    sub_capacity::check_sub_output,sub_step::sub_step,sub_finish::finish_sub};
use crate::contract::resource::finish::finish;
use super::{cost,reference,code,sealed,run::run_owned};
use cosmos_foundation::ErrorCode;

// 仅被测阶段前准备；tuple已在阶段前解构，不跨调用留存。
// 三片/state、N、capacity/layout/ledger保守占完整H_round，阶段对象另计。
fn phase_ledger(left:&[u32],right:&[u32],expected:&[u32],state:&CancellationState,phase:bool)->(ResourceLedger,NaturalCapacity,BufferLayout<u32>) {
    let natural=natural_from_canonical_limbs(left,state.token()).unwrap();
    let capacity=natural_sub_capacity(&natural).unwrap();let layout=capacity.allocation_layout();
    let borrowed=((left.len()+right.len()+expected.len())*size_of::<u32>()+size_of::<CancellationState>()) as u64;
    let model=reference::model();let selected=if phase {7}else{3};
    let control=u64::try_from(model[selected]).unwrap()+two_buffer_control_cost::<u32>().unwrap().max(resource_entry_control_cost::<u32>().unwrap());
    let limit=borrowed+control+layout.allocation_bytes();
    (ResourceLedger::new(borrowed,control,limit,limit).unwrap(),capacity,layout)
}

#[test]
fn initialization_cancel_preserves_256_initialized_words_then_releases_owner() {
    let mut left=[0_u32;257];left[256]=1;let right=[1];let expected=[u32::MAX;256];let state=CancellationState::new();
    let (ledger,capacity,layout)=phase_ledger(&left,&right,&expected,&state,true);
    let business={
        let allocated=BudgetedBuffer::<u32,Building>::try_allocate(&ledger,layout);
        let mut owner=allocated.unwrap();let owner_ref=&mut owner;let mut loan=owner_ref.loan();
        let target=capacity.limb_capacity();
        let mut filled={let fill_loan=&mut loan;fill_loan.fill_to(256,0,state.token())};
        let len_before={let read_loan=&loan;read_loan.len()};
        assert_eq!(filled,Ok(()));assert_eq!(len_before,256);state.request_cancel();
        filled={let fill_loan=&mut loan;fill_loan.fill_to(target,0,state.token())};
        let len_after={let read_loan=&loan;read_loan.len()};assert_eq!(len_after,256);
        match filled {Err(error)=>Err(error),Ok(())=>panic!("初始化取消后不得进入减法")}
    };
    let out=finish(&ledger,business,state.token());code(out.0,ErrorCode::Cancelled);sealed(&out);assert_eq!(out.1.high_water,out.1.limit);
    assert_eq!(out.1.exit,const {cost::phase_static_control()}.unwrap()+two_buffer_control_cost::<u32>().unwrap().max(resource_entry_control_cost::<u32>().unwrap()));
    std::println!("RBF08D_PHASE_FILL {:?}",out.1);
}

#[test]
fn borrow_segment_cancel_discards_partial_difference_without_finish_or_compare() {
    let mut left=[0_u32;257];left[256]=1;let right=[1];let expected=[u32::MAX;256];let state=CancellationState::new();
    let (ledger,capacity,layout)=phase_ledger(&left,&right,&expected,&state,true);
    let left_value=natural_from_canonical_limbs(&left,state.token()).unwrap();let right_value=natural_from_canonical_limbs(&right,state.token()).unwrap();
    let business={
        let allocated=BudgetedBuffer::<u32,Building>::try_allocate(&ledger,layout);let mut owner=allocated.unwrap();
        let owner_ref=&mut owner;let mut loan=owner_ref.loan();let target=capacity.limb_capacity();
        let fill_loan=&mut loan;let filled=fill_loan.fill_to(target,0,state.token());assert_eq!(filled,Ok(()));
        let read_loan=&loan;let filled_len=read_loan.len();assert_eq!(filled_len,target);
        let write_loan=&mut loan;let output=write_loan.as_mut_slice();
        let preflight_view=&*output;let checked=check_sub_output(&left_value,preflight_view,&capacity);let max_bits=checked.unwrap();
        let compared=compare_natural(&left_value,&right_value,state.token());let order=compared.unwrap();assert_eq!(order,Ordering::Greater);assert_eq!(max_bits,8193);
        let left_limbs=left_value.limbs();let right_limbs=right_value.limbs();
        let mut next=0_usize;let mut borrow=0_u64;let mut used=0_usize;
        let mut step_output=&mut *output;let mut next_ref=&mut next;let mut borrow_ref=&mut borrow;let mut used_ref=&mut used;
        let mut stepped=sub_step(left_limbs,right_limbs,step_output,next_ref,borrow_ref,used_ref,state.token());
        let finished=stepped.unwrap();assert!(!finished);assert_eq!((next,borrow,used),(256,1,256));
        assert!(output[..256].iter().all(|&x|x==u32::MAX));assert_eq!(output[256],0);state.request_cancel();
        step_output=&mut *output;next_ref=&mut next;borrow_ref=&mut borrow;used_ref=&mut used;
        stepped=sub_step(left_limbs,right_limbs,step_output,next_ref,borrow_ref,used_ref,state.token());
        assert_eq!((next,borrow,used),(256,1,256));assert_eq!(output[256],0);
        match stepped {Err(error)=>Err(error),Ok(_)=>panic!("取消半成品不得形成或比较数值")}
    };
    let out=finish(&ledger,business,state.token());code(out.0,ErrorCode::Cancelled);sealed(&out);assert_eq!(out.1.high_water,out.1.limit);
    std::println!("RBF08D_PHASE_STEP {:?}",out.1);
}

#[test]
fn completion_cancel_never_consumes_a_written_canonical_prefix() {
    let left=[0,1];let right=[1];let expected=[u32::MAX];let state=CancellationState::new();
    let (ledger,capacity,layout)=phase_ledger(&left,&right,&expected,&state,true);
    let left_value=natural_from_canonical_limbs(&left,state.token()).unwrap();let right_value=natural_from_canonical_limbs(&right,state.token()).unwrap();
    let business={
        let allocated=BudgetedBuffer::<u32,Building>::try_allocate(&ledger,layout);let mut owner=allocated.unwrap();
        let owner_ref=&mut owner;let mut loan=owner_ref.loan();let target=capacity.limb_capacity();
        let fill_loan=&mut loan;let filled=fill_loan.fill_to(target,0,state.token());assert_eq!(filled,Ok(()));
        let read_loan=&loan;let filled_len=read_loan.len();assert_eq!(filled_len,target);
        let write_loan=&mut loan;let output=write_loan.as_mut_slice();
        let preflight_view=&*output;let checked=check_sub_output(&left_value,preflight_view,&capacity);let max_bits=checked.unwrap();
        let compared=compare_natural(&left_value,&right_value,state.token());let order=compared.unwrap();assert_eq!(order,Ordering::Greater);
        let left_limbs=left_value.limbs();let right_limbs=right_value.limbs();
        let mut next=0_usize;let mut borrow=0_u64;let mut used=0_usize;
        let step_output=&mut *output;let next_ref=&mut next;let borrow_ref=&mut borrow;let used_ref=&mut used;
        let stepped=sub_step(left_limbs,right_limbs,step_output,next_ref,borrow_ref,used_ref,state.token());let finished=stepped.unwrap();
        assert!(finished);assert_eq!((next,borrow,used),(2,0,1));state.request_cancel();
        let finish_output=output;let completed=finish_sub(finish_output,next,borrow,used,max_bits,state.token());
        match completed {Err(error)=>Err(error),Ok(_)=>panic!("完成取消后不得消费数值")}
    };
    let out=finish(&ledger,business,state.token());code(out.0,ErrorCode::Cancelled);sealed(&out);assert_eq!(out.1.high_water,out.1.limit);
    std::println!("RBF08D_PHASE_FINISH {:?}",out.1);
}

#[test]
fn released_success_and_negative_error_keep_final_cancellation_precedence() {
    let left=[7];let right=[5];let expected=[2];
    {
    let state=CancellationState::new();
    let (ledger,capacity,layout)=phase_ledger(&left,&right,&expected,&state,false);
    let a=natural_from_canonical_limbs(&left,state.token()).unwrap();let b=natural_from_canonical_limbs(&right,state.token()).unwrap();let e=natural_from_canonical_limbs(&expected,state.token()).unwrap();
    let business=run_owned(&ledger,&a,&b,&e,&capacity,layout,state.token());assert_eq!(business,Ok(Ordering::Equal));
    assert_eq!(ledger.snapshot().state,LedgerState::Open);assert_eq!(ledger.snapshot().used,ledger.snapshot().exit);assert_eq!(ledger.snapshot().pending,0);
    state.request_cancel();let out=finish(&ledger,business,state.token());code(out.0,ErrorCode::Cancelled);sealed(&out);
    }
    // 前一Out/快照及账目已结束，不跨第二次真实业务保留额外J。
    {
    let state=CancellationState::new();
    let (ledger,capacity,layout)=phase_ledger(&right,&left,&expected,&state,false);
    let a=natural_from_canonical_limbs(&right,state.token()).unwrap();let b=natural_from_canonical_limbs(&left,state.token()).unwrap();let e=natural_from_canonical_limbs(&expected,state.token()).unwrap();
    let business=run_owned(&ledger,&a,&b,&e,&capacity,layout,state.token());
    assert_eq!(ledger.snapshot().state,LedgerState::Open);assert_eq!(ledger.snapshot().used,ledger.snapshot().exit);assert_eq!(ledger.snapshot().pending,0);
    state.request_cancel();let out=finish(&ledger,business,state.token());code(out.0,ErrorCode::InternalInvariantViolation);sealed(&out);
    }
}
