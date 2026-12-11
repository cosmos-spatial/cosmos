//! 完整单 owner 消费及确定性真实阶段调度；驱动断言/日志不计被测段。
//! 阶段测试不声称完整入口同栈收到同步注入；跨阶段实际对象仍在 E 覆盖内。

mod host;
mod copy;
pub(in crate::contract) mod finish;
pub(in crate::contract) mod cost;
mod reference;

use core::{cmp::Ordering,mem::size_of};
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerState,two_buffer_control_cost,resource_entry_control_cost};
use crate::{NaturalCapacity,natural_from_canonical_limbs,compare_step::compare_step};
use self::{host::{natural_round_trip,run_owned,Out},copy::{copy_left,copy_step},finish::finish};

fn code<T>(result: Result<T>, expected: ErrorCode) {
    match result {
        Err(error) => { assert_eq!(error.code,expected); assert_eq!(error.stage,None); assert_eq!(error.input_index,None); }
        Ok(_) => panic!("预期错误却成功"),
    }
}

fn sealed(out: &Out) {
    assert_eq!(out.1.state,LedgerState::Sealed);
    assert_eq!(out.1.used,out.1.exit);
    assert_eq!(out.1.pending,0);
}

// 仅阶段驱动准备；实际留存的一账目/布局分别由完整 Hround/X 覆盖。
// 输入和独立 state 的实际范围沿完整入口同口径，驱动请求/断言在阶段之外。
fn phase_ledger(left: &[u32], right: &[u32], _: &CancellationState) -> (ResourceLedger,BufferLayout<u32>) {
    let borrowed = u64::try_from((left.len()+right.len())*size_of::<u32>()+size_of::<CancellationState>()).unwrap();
    let control = u64::try_from(reference::model()[5]).unwrap()
        +two_buffer_control_cost::<u32>().unwrap().max(resource_entry_control_cost::<u32>().unwrap());
    let bits = if left.is_empty() {1} else {u64::try_from(left.len()).unwrap()*32};
    let layout = NaturalCapacity::for_max_bits(bits).unwrap().allocation_layout();
    let limit = borrowed+control+layout.allocation_bytes();
    (ResourceLedger::new(borrowed,control,limit,limit).unwrap(),layout)
}

#[test]
fn complete_host_success_empty_and_257_lowest_difference() {
    let left = [7_u32,1]; let right = [6_u32,1]; let state = CancellationState::new();
    let out = natural_round_trip(&left,&right,&state,0).unwrap();
    assert_eq!(out.0,Ok(Ordering::Greater)); sealed(&out);
    assert_eq!(out.1.borrowed,((left.len()+right.len())*size_of::<u32>()+size_of::<CancellationState>()) as u64);
    assert_eq!(out.1.high_water,out.1.limit);
    assert_eq!(out.1.limit,out.1.borrowed+out.1.exit+8);
    assert_eq!(out.1.reserved,out.1.limit);
    assert_eq!(left,[7,1]); assert_eq!(right,[6,1]);
    let left: [u32;0] = []; let right: [u32;0] = []; let state = CancellationState::new();
    let empty = natural_round_trip(&left,&right,&state,0).unwrap();
    assert_eq!(empty.0,Ok(Ordering::Equal)); sealed(&empty);
    assert_eq!(empty.1.borrowed,size_of::<CancellationState>() as u64);
    assert_eq!(empty.1.limit,empty.1.borrowed+empty.1.exit+4);
    assert_eq!(empty.1.high_water,empty.1.limit);
    let left = [1_u32;257]; let mut right = [1_u32;257]; right[0] = 2;
    let state = CancellationState::new();
    let long = natural_round_trip(&left,&right,&state,0).unwrap();
    assert_eq!(long.0,Ok(Ordering::Less)); sealed(&long);
    assert_eq!(long.1.limit,long.1.borrowed+long.1.exit+257*4);
    assert_eq!(long.1.high_water,long.1.limit);
    assert_eq!(left,[1;257]); assert_eq!(right[0],2); assert_eq!(right[256],1);
    std::println!("RBF08B_RESOURCE nonempty={:?} empty={:?} long257={:?}",out.1,empty.1,long.1);
}

#[test]
fn both_invalid_top_paths_release_the_real_owner() {
    let left = [1_u32,0]; let right = [1_u32]; let state = CancellationState::new();
    let out = natural_round_trip(&left,&right,&state,0).unwrap();
    code(out.0,ErrorCode::InternalInvariantViolation); sealed(&out);
    assert_eq!(out.1.high_water,out.1.limit);
    let left = [1_u32]; let right = [1_u32,0]; let state = CancellationState::new();
    let out = natural_round_trip(&left,&right,&state,0).unwrap();
    code(out.0,ErrorCode::InternalInvariantViolation); sealed(&out);
    assert_eq!(out.1.high_water,out.1.limit);
    assert_eq!(left,[1]); assert_eq!(right,[1,0]);
}

#[test]
fn budget_and_planning_failures_do_not_create_success_or_false_snapshots() {
    let left = [1_u32,1]; let right = [2_u32,1]; let state = CancellationState::new();
    let refused = natural_round_trip(&left,&right,&state,1).unwrap();
    code(refused.0,ErrorCode::BudgetExceeded); sealed(&refused);
    assert_eq!(refused.1.high_water,refused.1.borrowed+refused.1.exit);
    assert_eq!(refused.1.reserved,refused.1.limit-1);
    code(natural_round_trip(&left,&right,&state,9),ErrorCode::BudgetExceeded);
    code(natural_round_trip(&left,&right,&state,refused.1.limit+1),ErrorCode::RepresentationCapacityExceeded);
    state.request_cancel();
    code(natural_round_trip(&left,&right,&state,u64::MAX),ErrorCode::Cancelled);
    assert_eq!(left,[1,1]); assert_eq!(right,[2,1]);
    std::println!("RBF08B_RESOURCE_SHORTFALL1 {:?}",refused.1);
}

#[test]
fn actual_copy_step_cancellation_keeps_prefix_then_finishes_same_ledger() {
    let left = [1_u32;257]; let right = [2_u32;257]; let state = CancellationState::new();
    let (ledger,layout) = phase_ledger(&left,&right,&state);
    let business = {
        let mut owner = BudgetedBuffer::<u32,Building>::try_allocate(&ledger,layout).unwrap();
        assert_eq!(owner.allocation_bytes(),layout.allocation_bytes());
        let mut loan = owner.loan(); let mut next = 0;
        assert_eq!(copy_step(&left,&mut loan,&mut next,state.token()),Ok(false));
        assert_eq!(next,256); assert_eq!(loan.len(),256);
        state.request_cancel();
        match copy_step(&left,&mut loan,&mut next,state.token()) {
            Err(error) => {
                assert_eq!(error.code,ErrorCode::Cancelled);
                assert_eq!(next,256); assert_eq!(loan.len(),256);
                Err(error)
            }
            Ok(_) => panic!("取消后不得复制完成"),
        }
    };
    let out = finish(&ledger,business,state.token());
    code(out.0,ErrorCode::Cancelled); sealed(&out);
    assert_eq!(out.1.high_water,out.1.limit);
    assert_eq!(left,[1;257]); assert_eq!(right,[2;257]);
}

#[test]
fn actual_compare_step_cancellation_never_turns_none_into_equal() {
    let left = [1_u32;257]; let right = [1_u32;257]; let state = CancellationState::new();
    let (ledger,layout) = phase_ledger(&left,&right,&state);
    let business = {
        let mut owner = BudgetedBuffer::<u32,Building>::try_allocate(&ledger,layout).unwrap();
        let mut loan = owner.loan();
        copy_left(&left,&mut loan,state.token()).unwrap();
        assert_eq!(loan.len(),left.len());
        let a = natural_from_canonical_limbs(loan.as_slice(),state.token()).unwrap();
        let b = natural_from_canonical_limbs(&right,state.token()).unwrap(); let mut next = 257;
        assert_eq!(compare_step(a.limbs(),b.limbs(),&mut next,state.token()),Ok(None));
        assert_eq!(next,1); state.request_cancel();
        match compare_step(a.limbs(),b.limbs(),&mut next,state.token()) {
            Err(error) => { assert_eq!(next,1); Err(error) }
            Ok(_) => panic!("取消后不得形成相等"),
        }
    };
    let out = finish(&ledger,business,state.token());
    code(out.0,ErrorCode::Cancelled); sealed(&out);
}

#[test]
fn final_decision_observes_late_cancel_and_preserves_existing_business_error() {
    let left = [3_u32]; let right = [2_u32]; let state = CancellationState::new();
    let (ledger,layout) = phase_ledger(&left,&right,&state);
    let business = run_owned(&ledger,&left,&right,layout,state.token());
    assert_eq!(business,Ok(Ordering::Greater));
    assert_eq!(ledger.snapshot().used,ledger.snapshot().exit);
    state.request_cancel();
    let out = finish(&ledger,business,state.token()); code(out.0,ErrorCode::Cancelled); sealed(&out);
    let left = [3_u32]; let right = [0_u32]; let state = CancellationState::new();
    let (ledger,layout) = phase_ledger(&left,&right,&state);
    let business = run_owned(&ledger,&left,&right,layout,state.token());
    code(business,ErrorCode::InternalInvariantViolation); state.request_cancel();
    let out = finish(&ledger,business,state.token()); code(out.0,ErrorCode::InternalInvariantViolation); sealed(&out);
}

#[test]
fn actual_pending_fault_has_iiv_open_snapshot_and_explicit_cleanup() {
    let left = [1_u32]; let right = [1_u32]; let state = CancellationState::new();
    let (ledger,_) = phase_ledger(&left,&right,&state);
    let pending = ledger.lock(1).unwrap();
    state.request_cancel();
    let out = finish(&ledger,Ok(Ordering::Equal),state.token());
    code(out.0,ErrorCode::InternalInvariantViolation);
    assert_eq!(out.1.state,LedgerState::Open); assert_eq!(out.1.pending,1);
    pending.cancel();
    let cleaned = finish(&ledger,Err(Error::new(ErrorCode::InternalInvariantViolation)),state.token());
    code(cleaned.0,ErrorCode::InternalInvariantViolation); sealed(&cleaned);
}

#[test]
fn complete_host_frames_match_independent_u128_and_strict_sources() {
    let expected = reference::model(); let leaf = cost::inputs(); let loan = leaf.loan.as_ref().unwrap();
    let step = cost::copy_step(&[leaf.observe,leaf.len,leaf.read,Some(loan.append),leaf.error]);
    let copy = cost::copy(step);
    let run = cost::run(&[copy,leaf.numeric,Some(loan.len),Some(loan.slice)]);
    let decide = cost::decide(leaf.observe); let finish = cost::finish(decide);
    let actual = [step,copy,run,decide,finish,cost::static_control()];
    for (actual,expected) in actual.into_iter().zip(expected) { assert_eq!(actual.map(u128::from),Some(expected)); }
    for index in 0..10 {
        let mut input = cost::inputs();
        match index {
            0 => input.error=None, 1 => input.observe=None, 2 => input.read=None, 3 => input.len=None,
            4 => input.numeric=None, 5 => input.loan=None, 6 => input.to_u64=None,
            7 => input.binary=None, 8 => input.allocation=None, 9 => input.query03b=None, _ => unreachable!(),
        }
        assert_eq!(cost::compute(&input),None,"宿主未知来源={index}");
    }
    assert_eq!(cost::copy_step(&[Some(u64::MAX);5]),None);
    assert_eq!(cost::copy(Some(u64::MAX)),None);
    assert_eq!(cost::run(&[Some(u64::MAX);4]),None);
    assert_eq!(cost::decide(Some(u64::MAX)),None);
    assert_eq!(cost::finish(Some(u64::MAX)),None);
    for index in 0..12 { let mut c=[Some(1000);12]; c[index]=None; assert_eq!(cost::round(&c),None); }
    assert_eq!(cost::round(&[Some(u64::MAX);12]),None);
    let runtime = two_buffer_control_cost::<u32>().unwrap().max(resource_entry_control_cost::<u32>().unwrap());
    std::println!("RBF08B_HOST_COST frames={expected:?} M03B32={} K32={} E={} Out={} Ledger={} Loan={} Budgeted={} ResultOut={}",
        two_buffer_control_cost::<u32>().unwrap(),resource_entry_control_cost::<u32>().unwrap(),expected[5]+runtime as u128,
        size_of::<Out>(),size_of::<ResourceLedger>(),size_of::<cosmos_memory::LoanBuffer<'_,u32>>(),
        size_of::<BudgetedBuffer<'_,u32,Building>>(),size_of::<Result<Out>>());
}
