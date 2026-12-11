//! 完整外层准备，B含真实backing、活RationalRef及state，D按唯一真实Layout。
//! 四父分别展开准备，不增加运行模式、闭包或调度父。
use core::mem::size_of;
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result,checked::{checked_usize_to_u64,checked_add,checked_mul,checked_sub}};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{ResourceLedger,two_buffer_control_cost,resource_entry_control_cost};
use crate::{RationalRef,rational_square_capacity,common::observe};
use super::{cost,run::run_owned,finish::finish_square};
use super::host::Out;
use super::phases::{run_fill_cancel,run_between_cancel};
/// 固定输入须在规范化借出前取得两个确切完整长度，backing、RationalRef、state互不交。
/// 完整准备O(1)，仅运行父取得owner；原错保持，成功末取消在真实归还及seal后观察。
pub(super) fn fill_round_trip(input:&RationalRef<'_,'_>,numerator_retained:usize,denominator_retained:usize,state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token();let observed=observe(token);match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let element_size=size_of::<u32>();let state_size=size_of::<CancellationState>();let rational_size=size_of::<RationalRef<'_,'_>>();
    let mut checked=checked_usize_to_u64(numerator_retained);let n_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(denominator_retained);let d_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size);let element_bytes=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size);let state_bytes=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(rational_size);let rational_bytes=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(n_count,d_count);let total_input_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_input_count,element_bytes);let input_array_bytes=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(input_array_bytes,rational_bytes);let arrays_and_value=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(arrays_and_value,state_bytes);let borrowed=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let planned=rational_square_capacity(input);let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)};
    let (s_capacity,r_capacity,c_capacity)=capacities;let s_capacity_ref=&s_capacity;let r_capacity_ref=&r_capacity;let c_capacity_ref=&c_capacity;
    let s_slots=s_capacity_ref.limb_capacity();let r_slots=r_capacity_ref.limb_capacity();let c_slots=c_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(s_slots);let s_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots);let r_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(c_slots);let c_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(s_count,r_count);let sr_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(sr_count,c_count);let packed_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(packed_count);let layout=match layout_planned {Ok(layout)=>layout,Err(error)=>return Err(error)};
    let layout_ref=&layout;let payload=layout_ref.allocation_bytes();
    checked=const {cost::static_control()};let static_control=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>();let e03b=match query_result {Ok(value)=>value,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>();let entry=match query_result {Ok(value)=>value,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry;let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound);let control=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control);let fixed=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload);let limit=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall);let reserved=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit);let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)};let ledger_ref=&ledger;
    let business=run_fill_cancel(ledger_ref,layout,state,token);
    let finished=finish_square(ledger_ref,business,token);Ok(finished)
}

/// 固定输入须在规范化借出前取得两个确切完整长度，backing、RationalRef、state互不交。
/// 完整准备O(1)，仅运行父取得owner；原错保持，成功末取消在真实归还及seal后观察。
pub(super) fn between_round_trip(input:&RationalRef<'_,'_>,numerator_retained:usize,denominator_retained:usize,state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token();let observed=observe(token);match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let element_size=size_of::<u32>();let state_size=size_of::<CancellationState>();let rational_size=size_of::<RationalRef<'_,'_>>();
    let mut checked=checked_usize_to_u64(numerator_retained);let n_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(denominator_retained);let d_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size);let element_bytes=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size);let state_bytes=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(rational_size);let rational_bytes=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(n_count,d_count);let total_input_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_input_count,element_bytes);let input_array_bytes=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(input_array_bytes,rational_bytes);let arrays_and_value=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(arrays_and_value,state_bytes);let borrowed=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let planned=rational_square_capacity(input);let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)};
    let (s_capacity,r_capacity,c_capacity)=capacities;let s_capacity_ref=&s_capacity;let r_capacity_ref=&r_capacity;let c_capacity_ref=&c_capacity;
    let s_slots=s_capacity_ref.limb_capacity();let r_slots=r_capacity_ref.limb_capacity();let c_slots=c_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(s_slots);let s_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots);let r_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(c_slots);let c_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(s_count,r_count);let sr_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(sr_count,c_count);let packed_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(packed_count);let layout=match layout_planned {Ok(layout)=>layout,Err(error)=>return Err(error)};
    let layout_ref=&layout;let payload=layout_ref.allocation_bytes();
    checked=const {cost::static_control()};let static_control=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>();let e03b=match query_result {Ok(value)=>value,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>();let entry=match query_result {Ok(value)=>value,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry;let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound);let control=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control);let fixed=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload);let limit=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall);let reserved=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit);let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)};let ledger_ref=&ledger;
    let business=run_between_cancel(ledger_ref,input,s_capacity_ref,r_capacity_ref,c_capacity_ref,layout,state,token);
    let finished=finish_square(ledger_ref,business,token);Ok(finished)
}

/// 固定输入须在规范化借出前取得两个确切完整长度，backing、RationalRef、state互不交。
/// 完整准备O(1)，仅运行父取得owner；原错保持，成功末取消在真实归还及seal后观察。
pub(super) fn late_round_trip(input:&RationalRef<'_,'_>,numerator_retained:usize,denominator_retained:usize,state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token();let observed=observe(token);match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let element_size=size_of::<u32>();let state_size=size_of::<CancellationState>();let rational_size=size_of::<RationalRef<'_,'_>>();
    let mut checked=checked_usize_to_u64(numerator_retained);let n_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(denominator_retained);let d_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size);let element_bytes=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size);let state_bytes=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(rational_size);let rational_bytes=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(n_count,d_count);let total_input_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_input_count,element_bytes);let input_array_bytes=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(input_array_bytes,rational_bytes);let arrays_and_value=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(arrays_and_value,state_bytes);let borrowed=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let planned=rational_square_capacity(input);let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)};
    let (s_capacity,r_capacity,c_capacity)=capacities;let s_capacity_ref=&s_capacity;let r_capacity_ref=&r_capacity;let c_capacity_ref=&c_capacity;
    let s_slots=s_capacity_ref.limb_capacity();let r_slots=r_capacity_ref.limb_capacity();let c_slots=c_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(s_slots);let s_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots);let r_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(c_slots);let c_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(s_count,r_count);let sr_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(sr_count,c_count);let packed_count=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(packed_count);let layout=match layout_planned {Ok(layout)=>layout,Err(error)=>return Err(error)};
    let layout_ref=&layout;let payload=layout_ref.allocation_bytes();
    checked=const {cost::static_control()};let static_control=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>();let e03b=match query_result {Ok(value)=>value,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>();let entry=match query_result {Ok(value)=>value,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry;let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound);let control=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control);let fixed=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload);let limit=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall);let reserved=match checked {Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit);let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)};let ledger_ref=&ledger;
    let business=run_owned(ledger_ref,input,s_capacity_ref,r_capacity_ref,c_capacity_ref,layout,token);
    state.request_cancel();
    let finished=finish_square(ledger_ref,business,token);Ok(finished)
}
