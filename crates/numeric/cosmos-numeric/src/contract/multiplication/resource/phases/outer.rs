//! 四阶段各自完整准备，无公共准备helper/tuple或运行模式；不多藏费用槽。
use core::{mem::size_of};
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result};
use cosmos_foundation::checked::{checked_usize_to_u64,checked_add,checked_mul,checked_sub};
use cosmos_runtime::{ResourceLedger,two_buffer_control_cost,resource_entry_control_cost};
use crate::{natural_from_canonical_limbs,natural_mul_capacity,common::observe};
use crate::contract::resource::finish::finish;

use super::super::{phase_cost,host::Out};
use super::{fill::run_fill,clear::run_clear,step::run_step,finish::run_finish};
/// 完整参数/保留槽分别对应H_round2；B计真实不交输入片和state，D完整持有到归还。
/// E=静态父链+Runtime，全部尺寸/预算受检；准备失败外Err，业务结束实际归还后沿既有finish。
/// 单owner无借用逃逸；初始化/计算复杂度由对应业务父给出，控制O(1)，不代机器栈证明。
pub(in crate::contract::multiplication::resource) fn fill_round_trip(left:&[u32],right:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token);
    match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let nl=left.len(); let nr=right.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(nl);
    let left_count=match checked {Some(left_count)=>left_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(nr);
    let right_count=match checked {Some(right_count)=>right_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};

    checked=checked_usize_to_u64(element_size);
    let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size);
    let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(left_count,right_count);

    let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes);
    let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes);
    let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let left_constructed=natural_from_canonical_limbs(left,token);
    let left_value=match left_constructed {Ok(left_value)=>left_value,Err(error)=>return Err(error)};
    let left_ref=&left_value;
    let right_constructed=natural_from_canonical_limbs(right,token);
    let right_value=match right_constructed {Ok(right_value)=>right_value,Err(error)=>return Err(error)};
    let right_ref=&right_value;

    let planned=natural_mul_capacity(left_ref,right_ref);
    let capacity=match planned {Ok(capacity)=>capacity,Err(error)=>return Err(error)};
    let capacity_ref=&capacity; let layout=capacity_ref.allocation_layout();
    let layout_ref=&layout; let payload=layout_ref.allocation_bytes();
    checked=const {phase_cost::static_control()};
    let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>();
    let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>();
    let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound);
    let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control);
    let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload);
    let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall);
    let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit);
    let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)};
    let ledger_ref=&ledger;
    let run_result=run_fill(ledger_ref,capacity_ref,layout,state,token);

    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}

/// 完整参数/保留槽分别对应H_round2；B计真实不交输入片和state，D完整持有到归还。
/// E=静态父链+Runtime，全部尺寸/预算受检；准备失败外Err，业务结束实际归还后沿既有finish。
/// 单owner无借用逃逸；初始化/计算复杂度由对应业务父给出，控制O(1)，不代机器栈证明。
pub(in crate::contract::multiplication::resource) fn clear_round_trip(left:&[u32],right:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token);
    match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let nl=left.len(); let nr=right.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(nl);
    let left_count=match checked {Some(left_count)=>left_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(nr);
    let right_count=match checked {Some(right_count)=>right_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};

    checked=checked_usize_to_u64(element_size);
    let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size);
    let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(left_count,right_count);

    let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes);
    let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes);
    let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let left_constructed=natural_from_canonical_limbs(left,token);
    let left_value=match left_constructed {Ok(left_value)=>left_value,Err(error)=>return Err(error)};
    let left_ref=&left_value;
    let right_constructed=natural_from_canonical_limbs(right,token);
    let right_value=match right_constructed {Ok(right_value)=>right_value,Err(error)=>return Err(error)};
    let right_ref=&right_value;

    let planned=natural_mul_capacity(left_ref,right_ref);
    let capacity=match planned {Ok(capacity)=>capacity,Err(error)=>return Err(error)};
    let capacity_ref=&capacity; let layout=capacity_ref.allocation_layout();
    let layout_ref=&layout; let payload=layout_ref.allocation_bytes();
    checked=const {phase_cost::static_control()};
    let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>();
    let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>();
    let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound);
    let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control);
    let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload);
    let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall);
    let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit);
    let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)};
    let ledger_ref=&ledger;
    let run_result=run_clear(ledger_ref,left_ref,right_ref,capacity_ref,layout,state,token);

    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}

/// 完整参数/保留槽分别对应H_round2；B计真实不交输入片和state，D完整持有到归还。
/// E=静态父链+Runtime，全部尺寸/预算受检；准备失败外Err，业务结束实际归还后沿既有finish。
/// 单owner无借用逃逸；初始化/计算复杂度由对应业务父给出，控制O(1)，不代机器栈证明。
pub(in crate::contract::multiplication::resource) fn step_round_trip(left:&[u32],right:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token);
    match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let nl=left.len(); let nr=right.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(nl);
    let left_count=match checked {Some(left_count)=>left_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(nr);
    let right_count=match checked {Some(right_count)=>right_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};

    checked=checked_usize_to_u64(element_size);
    let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size);
    let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(left_count,right_count);

    let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes);
    let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes);
    let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let left_constructed=natural_from_canonical_limbs(left,token);
    let left_value=match left_constructed {Ok(left_value)=>left_value,Err(error)=>return Err(error)};
    let left_ref=&left_value;
    let right_constructed=natural_from_canonical_limbs(right,token);
    let right_value=match right_constructed {Ok(right_value)=>right_value,Err(error)=>return Err(error)};
    let right_ref=&right_value;

    let planned=natural_mul_capacity(left_ref,right_ref);
    let capacity=match planned {Ok(capacity)=>capacity,Err(error)=>return Err(error)};
    let capacity_ref=&capacity; let layout=capacity_ref.allocation_layout();
    let layout_ref=&layout; let payload=layout_ref.allocation_bytes();
    checked=const {phase_cost::static_control()};
    let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>();
    let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>();
    let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound);
    let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control);
    let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload);
    let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall);
    let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit);
    let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)};
    let ledger_ref=&ledger;
    let run_result=run_step(ledger_ref,left_ref,right_ref,capacity_ref,layout,state,token);

    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}

/// 完整参数/保留槽分别对应H_round2；B计真实不交输入片和state，D完整持有到归还。
/// E=静态父链+Runtime，全部尺寸/预算受检；准备失败外Err，业务结束实际归还后沿既有finish。
/// 单owner无借用逃逸；初始化/计算复杂度由对应业务父给出，控制O(1)，不代机器栈证明。
pub(in crate::contract::multiplication::resource) fn finish_round_trip(left:&[u32],right:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token);
    match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let nl=left.len(); let nr=right.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(nl);
    let left_count=match checked {Some(left_count)=>left_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(nr);
    let right_count=match checked {Some(right_count)=>right_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};

    checked=checked_usize_to_u64(element_size);
    let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size);
    let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(left_count,right_count);

    let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes);
    let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes);
    let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let left_constructed=natural_from_canonical_limbs(left,token);
    let left_value=match left_constructed {Ok(left_value)=>left_value,Err(error)=>return Err(error)};
    let left_ref=&left_value;
    let right_constructed=natural_from_canonical_limbs(right,token);
    let right_value=match right_constructed {Ok(right_value)=>right_value,Err(error)=>return Err(error)};
    let right_ref=&right_value;

    let planned=natural_mul_capacity(left_ref,right_ref);
    let capacity=match planned {Ok(capacity)=>capacity,Err(error)=>return Err(error)};
    let capacity_ref=&capacity; let layout=capacity_ref.allocation_layout();
    let layout_ref=&layout; let payload=layout_ref.allocation_bytes();
    checked=const {phase_cost::static_control()};
    let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>();
    let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>();
    let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound);
    let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control);
    let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload);
    let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall);
    let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit);
    let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)};
    let ledger_ref=&ledger;
    let run_result=run_finish(ledger_ref,left_ref,right_ref,capacity_ref,layout,state,token);

    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}
