//! 普通与迟到取消完整资源准备；源码对象费用不代机器栈。
use core::{mem::size_of,cmp::Ordering};
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result,checked::{checked_usize_to_u64,checked_add,checked_mul,checked_sub}};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{ResourceLedger,LedgerSnapshot,two_buffer_control_cost,resource_entry_control_cost};
use crate::{natural_from_canonical_limbs,natural_sqrt_rem_capacity,common::observe};
use crate::contract::resource::finish::finish;
use super::{cost,run::run_owned};
pub(super) type Out=(Result<Ordering>,LedgerSnapshot);
/// 实际借入片与state计B，两完整布局计D；E为完整本父链加max(M,K)。
/// 全部受检准备后创建账目，业务归还两owner后唯一finish；外Err不伪造snapshot。
/// O(1)准备控制，N位业务O(N²)位工作，无共享写、借用逃逸或清理分配。
pub(super) fn sqrt_round_trip(n:&[u32],expected_s:&[u32],expected_r:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let n_len=n.len();
    let expected_s_len=expected_s.len();
    let expected_r_len=expected_r.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(n_len); let n_count=match checked {Some(n_count)=>n_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(expected_s_len); let expected_s_count=match checked {Some(expected_s_count)=>expected_s_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(expected_r_len); let expected_r_count=match checked {Some(expected_r_count)=>expected_r_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(n_count,expected_s_count); let pair_count=match checked {Some(pair_count)=>pair_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(pair_count,expected_r_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let n_constructed=natural_from_canonical_limbs(n,token); let n_value=match n_constructed {Ok(n_value)=>n_value,Err(error)=>return Err(error)}; let n_ref=&n_value;
    let expected_s_constructed=natural_from_canonical_limbs(expected_s,token); let expected_s_value=match expected_s_constructed {Ok(expected_s_value)=>expected_s_value,Err(error)=>return Err(error)}; let expected_s_ref=&expected_s_value;
    let expected_r_constructed=natural_from_canonical_limbs(expected_r,token); let expected_r_value=match expected_r_constructed {Ok(expected_r_value)=>expected_r_value,Err(error)=>return Err(error)}; let expected_r_ref=&expected_r_value;
    let planned=natural_sqrt_rem_capacity(n_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (s_capacity,r_capacity,c_capacity)=capacities;
    let s_capacity_ref=&s_capacity; let r_capacity_ref=&r_capacity; let c_capacity_ref=&c_capacity;
    let s_slots=s_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(s_slots); let s_slot_count=match checked {Some(s_slot_count)=>s_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_slot_count=match checked {Some(r_slot_count)=>r_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(s_slot_count,r_slot_count); let output_count=match checked {Some(output_count)=>output_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(output_count); let output_layout=match layout_planned {Ok(output_layout)=>output_layout,Err(error)=>return Err(error)}; let scratch_layout=c_capacity_ref.allocation_layout();
    let output_layout_ref=&output_layout; let scratch_layout_ref=&scratch_layout; let output_payload=output_layout_ref.allocation_bytes(); let scratch_payload=scratch_layout_ref.allocation_bytes();
    checked=checked_add(output_payload,scratch_payload); let payload=match checked {Some(payload)=>payload,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=const {cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_owned(ledger_ref,n_ref,expected_s_ref,expected_r_ref,s_capacity_ref,r_capacity_ref,c_capacity_ref,output_layout,scratch_layout,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}
/// 实际借入片与state计B，两完整布局计D；E为完整本父链加max(M,K)。
/// 全部受检准备后创建账目，业务归还两owner后唯一finish；外Err不伪造snapshot。
/// O(1)准备控制，N位业务O(N²)位工作，无共享写、借用逃逸或清理分配。
pub(super) fn after_run_cancel_round_trip(n:&[u32],expected_s:&[u32],expected_r:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let n_len=n.len();
    let expected_s_len=expected_s.len();
    let expected_r_len=expected_r.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(n_len); let n_count=match checked {Some(n_count)=>n_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(expected_s_len); let expected_s_count=match checked {Some(expected_s_count)=>expected_s_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(expected_r_len); let expected_r_count=match checked {Some(expected_r_count)=>expected_r_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(n_count,expected_s_count); let pair_count=match checked {Some(pair_count)=>pair_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(pair_count,expected_r_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let n_constructed=natural_from_canonical_limbs(n,token); let n_value=match n_constructed {Ok(n_value)=>n_value,Err(error)=>return Err(error)}; let n_ref=&n_value;
    let expected_s_constructed=natural_from_canonical_limbs(expected_s,token); let expected_s_value=match expected_s_constructed {Ok(expected_s_value)=>expected_s_value,Err(error)=>return Err(error)}; let expected_s_ref=&expected_s_value;
    let expected_r_constructed=natural_from_canonical_limbs(expected_r,token); let expected_r_value=match expected_r_constructed {Ok(expected_r_value)=>expected_r_value,Err(error)=>return Err(error)}; let expected_r_ref=&expected_r_value;
    let planned=natural_sqrt_rem_capacity(n_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (s_capacity,r_capacity,c_capacity)=capacities;
    let s_capacity_ref=&s_capacity; let r_capacity_ref=&r_capacity; let c_capacity_ref=&c_capacity;
    let s_slots=s_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(s_slots); let s_slot_count=match checked {Some(s_slot_count)=>s_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_slot_count=match checked {Some(r_slot_count)=>r_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(s_slot_count,r_slot_count); let output_count=match checked {Some(output_count)=>output_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(output_count); let output_layout=match layout_planned {Ok(output_layout)=>output_layout,Err(error)=>return Err(error)}; let scratch_layout=c_capacity_ref.allocation_layout();
    let output_layout_ref=&output_layout; let scratch_layout_ref=&scratch_layout; let output_payload=output_layout_ref.allocation_bytes(); let scratch_payload=scratch_layout_ref.allocation_bytes();
    checked=checked_add(output_payload,scratch_payload); let payload=match checked {Some(payload)=>payload,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=const {cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_owned(ledger_ref,n_ref,expected_s_ref,expected_r_ref,s_capacity_ref,r_capacity_ref,c_capacity_ref,output_layout,scratch_layout,token);
    state.request_cancel();
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}
