//! 完整外层：真实B、两完整D及C+max(M+额外Loan,Krt)逐项受检；不代机器栈。
use core::mem::size_of;
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result,checked::{checked_usize_to_u64,checked_add,checked_mul,checked_sub}};
use cosmos_memory::{BufferLayout,LoanBuffer};
use cosmos_runtime::{ResourceLedger,two_buffer_control_cost,resource_entry_control_cost};
use crate::{natural_from_canonical_limbs,natural_gcd_capacity,common::observe};
use crate::contract::resource::finish::finish;
use core::cmp::Ordering;
use cosmos_runtime::LedgerSnapshot;
use super::{cost,run::run_owned};
pub(super) type Out=(Result<Ordering>,LedgerSnapshot);
/// 三实际不交输入与独立state计B，全部借用/Loan/owner结束并归还后唯一finish。
/// 准备失败外Err不伪造快照；原业务错/封账优先/仅成功末取消保持。
/// O(1)控制准备，业务O(K³)，无借用逃逸或共享写。
pub(super) fn gcd_round_trip(left:&[u32],right:&[u32],expected:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let nl=left.len(); let nr=right.len(); let ne=expected.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(nl); let left_count=match checked {Some(left_count)=>left_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(nr); let right_count=match checked {Some(right_count)=>right_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(ne); let expected_count=match checked {Some(expected_count)=>expected_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(left_count,right_count); let pair_count=match checked {Some(pair_count)=>pair_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))}; checked=checked_add(pair_count,expected_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let left_constructed=natural_from_canonical_limbs(left,token); let left_value=match left_constructed {Ok(left_value)=>left_value,Err(error)=>return Err(error)}; let left_ref=&left_value;
    let right_constructed=natural_from_canonical_limbs(right,token); let right_value=match right_constructed {Ok(right_value)=>right_value,Err(error)=>return Err(error)}; let right_ref=&right_value;
    let expected_constructed=natural_from_canonical_limbs(expected,token); let expected_value=match expected_constructed {Ok(expected_value)=>expected_value,Err(error)=>return Err(error)}; let expected_ref=&expected_value;
    let planned=natural_gcd_capacity(left_ref,right_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (g_capacity,scratch_capacity)=capacities;
    let g_capacity_ref=&g_capacity; let scratch_capacity_ref=&scratch_capacity;
    let g_layout=g_capacity_ref.allocation_layout(); let scratch_slots=scratch_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(scratch_slots); let scratch_count=match checked {Some(scratch_count)=>scratch_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(scratch_count,3); let scratch_total=match checked {Some(scratch_total)=>scratch_total,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let scratch_planned=BufferLayout::<u32>::for_capacity(scratch_total); let scratch_layout=match scratch_planned {Ok(scratch_layout)=>scratch_layout,Err(error)=>return Err(error)};
    let g_layout_ref=&g_layout; let scratch_layout_ref=&scratch_layout; let g_payload=g_layout_ref.allocation_bytes(); let scratch_payload=scratch_layout_ref.allocation_bytes();
    checked=checked_add(g_payload,scratch_payload); let payload=match checked {Some(payload)=>payload,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=const {cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    checked=const {crate::cost::arithmetic::size::<LoanBuffer<'_,u32>>()}; let loan_extra=match checked {Some(loan_extra)=>loan_extra,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(e03b,loan_extra); let e03b_two=match checked {Some(e03b_two)=>e03b_two,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b_two>entry; let runtime_bound=if runtime_larger {e03b_two}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_owned(ledger_ref,left_ref,right_ref,expected_ref,g_capacity_ref,scratch_capacity_ref,g_layout,scratch_layout,token);

    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}
/// 三实际不交输入与独立state计B，全部借用/Loan/owner结束并归还后唯一finish。
/// 准备失败外Err不伪造快照；原业务错/封账优先/仅成功末取消保持。
/// O(1)控制准备，业务O(K³)，无借用逃逸或共享写。
pub(super) fn after_run_cancel_round_trip(left:&[u32],right:&[u32],expected:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let nl=left.len(); let nr=right.len(); let ne=expected.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(nl); let left_count=match checked {Some(left_count)=>left_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(nr); let right_count=match checked {Some(right_count)=>right_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(ne); let expected_count=match checked {Some(expected_count)=>expected_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(left_count,right_count); let pair_count=match checked {Some(pair_count)=>pair_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))}; checked=checked_add(pair_count,expected_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let left_constructed=natural_from_canonical_limbs(left,token); let left_value=match left_constructed {Ok(left_value)=>left_value,Err(error)=>return Err(error)}; let left_ref=&left_value;
    let right_constructed=natural_from_canonical_limbs(right,token); let right_value=match right_constructed {Ok(right_value)=>right_value,Err(error)=>return Err(error)}; let right_ref=&right_value;
    let expected_constructed=natural_from_canonical_limbs(expected,token); let expected_value=match expected_constructed {Ok(expected_value)=>expected_value,Err(error)=>return Err(error)}; let expected_ref=&expected_value;
    let planned=natural_gcd_capacity(left_ref,right_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (g_capacity,scratch_capacity)=capacities;
    let g_capacity_ref=&g_capacity; let scratch_capacity_ref=&scratch_capacity;
    let g_layout=g_capacity_ref.allocation_layout(); let scratch_slots=scratch_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(scratch_slots); let scratch_count=match checked {Some(scratch_count)=>scratch_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(scratch_count,3); let scratch_total=match checked {Some(scratch_total)=>scratch_total,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let scratch_planned=BufferLayout::<u32>::for_capacity(scratch_total); let scratch_layout=match scratch_planned {Ok(scratch_layout)=>scratch_layout,Err(error)=>return Err(error)};
    let g_layout_ref=&g_layout; let scratch_layout_ref=&scratch_layout; let g_payload=g_layout_ref.allocation_bytes(); let scratch_payload=scratch_layout_ref.allocation_bytes();
    checked=checked_add(g_payload,scratch_payload); let payload=match checked {Some(payload)=>payload,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=const {cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    checked=const {crate::cost::arithmetic::size::<LoanBuffer<'_,u32>>()}; let loan_extra=match checked {Some(loan_extra)=>loan_extra,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(e03b,loan_extra); let e03b_two=match checked {Some(e03b_two)=>e03b_two,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b_two>entry; let runtime_bound=if runtime_larger {e03b_two}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_owned(ledger_ref,left_ref,right_ref,expected_ref,g_capacity_ref,scratch_capacity_ref,g_layout,scratch_layout,token);
    state.request_cancel();
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}
