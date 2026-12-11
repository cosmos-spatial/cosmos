//! 每个阶段独立完整外层；统一采用八阶段家族严格上界。
use core::{mem::size_of};
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result,checked::{checked_usize_to_u64,checked_add,checked_mul,checked_sub}};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{ResourceLedger,two_buffer_control_cost,resource_entry_control_cost};
use crate::{natural_from_canonical_limbs,natural_sqrt_rem_capacity,common::observe};
use crate::contract::resource::finish::finish;
use super::super::{phase_cost,host::Out};
use super::fill::run_fill;
use super::clear::run_clear;
use super::threshold::run_threshold;
use super::shift2::run_shift2;
use super::compare::run_compare;
use super::sub::run_sub;
use super::root_shift::run_root_shift;
use super::finish::run_finish;
/// 实际借入片与state计B，两完整布局计D；E为完整本父链加max(M,K)。
/// 全部受检准备后创建账目，业务归还两owner后唯一finish；外Err不伪造snapshot。
/// O(1)准备控制，N位业务O(N²)位工作，无共享写、借用逃逸或清理分配。
pub(in crate::contract::square_root::resource) fn fill_round_trip(n:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let n_len=n.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(n_len); let n_count=match checked {Some(n_count)=>n_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(n_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let n_constructed=natural_from_canonical_limbs(n,token); let n_value=match n_constructed {Ok(n_value)=>n_value,Err(error)=>return Err(error)}; let n_ref=&n_value;
    let planned=natural_sqrt_rem_capacity(n_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (s_capacity,r_capacity,c_capacity)=capacities;
    let s_capacity_ref=&s_capacity; let r_capacity_ref=&r_capacity; let c_capacity_ref=&c_capacity;
    let s_slots=s_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(s_slots); let s_slot_count=match checked {Some(s_slot_count)=>s_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_slot_count=match checked {Some(r_slot_count)=>r_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(s_slot_count,r_slot_count); let output_count=match checked {Some(output_count)=>output_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(output_count); let output_layout=match layout_planned {Ok(output_layout)=>output_layout,Err(error)=>return Err(error)}; let scratch_layout=c_capacity_ref.allocation_layout();
    let output_layout_ref=&output_layout; let scratch_layout_ref=&scratch_layout; let output_payload=output_layout_ref.allocation_bytes(); let scratch_payload=scratch_layout_ref.allocation_bytes();
    checked=checked_add(output_payload,scratch_payload); let payload=match checked {Some(payload)=>payload,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=const {phase_cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_fill(ledger_ref,n_ref,s_capacity_ref,r_capacity_ref,c_capacity_ref,output_layout,scratch_layout,state,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}

/// 实际借入片与state计B，两完整布局计D；E为完整本父链加max(M,K)。
/// 全部受检准备后创建账目，业务归还两owner后唯一finish；外Err不伪造snapshot。
/// O(1)准备控制，N位业务O(N²)位工作，无共享写、借用逃逸或清理分配。
pub(in crate::contract::square_root::resource) fn clear_round_trip(n:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let n_len=n.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(n_len); let n_count=match checked {Some(n_count)=>n_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(n_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let n_constructed=natural_from_canonical_limbs(n,token); let n_value=match n_constructed {Ok(n_value)=>n_value,Err(error)=>return Err(error)}; let n_ref=&n_value;
    let planned=natural_sqrt_rem_capacity(n_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (s_capacity,r_capacity,c_capacity)=capacities;
    let s_capacity_ref=&s_capacity; let r_capacity_ref=&r_capacity; let c_capacity_ref=&c_capacity;
    let s_slots=s_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(s_slots); let s_slot_count=match checked {Some(s_slot_count)=>s_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_slot_count=match checked {Some(r_slot_count)=>r_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(s_slot_count,r_slot_count); let output_count=match checked {Some(output_count)=>output_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(output_count); let output_layout=match layout_planned {Ok(output_layout)=>output_layout,Err(error)=>return Err(error)}; let scratch_layout=c_capacity_ref.allocation_layout();
    let output_layout_ref=&output_layout; let scratch_layout_ref=&scratch_layout; let output_payload=output_layout_ref.allocation_bytes(); let scratch_payload=scratch_layout_ref.allocation_bytes();
    checked=checked_add(output_payload,scratch_payload); let payload=match checked {Some(payload)=>payload,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=const {phase_cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_clear(ledger_ref,n_ref,s_capacity_ref,r_capacity_ref,c_capacity_ref,output_layout,scratch_layout,state,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}

/// 实际借入片与state计B，两完整布局计D；E为完整本父链加max(M,K)。
/// 全部受检准备后创建账目，业务归还两owner后唯一finish；外Err不伪造snapshot。
/// O(1)准备控制，N位业务O(N²)位工作，无共享写、借用逃逸或清理分配。
pub(in crate::contract::square_root::resource) fn threshold_round_trip(n:&[u32],seed:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let n_len=n.len();
    let seed_len=seed.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(n_len); let n_count=match checked {Some(n_count)=>n_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(seed_len); let seed_count=match checked {Some(seed_count)=>seed_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(n_count,seed_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let n_constructed=natural_from_canonical_limbs(n,token); let n_value=match n_constructed {Ok(n_value)=>n_value,Err(error)=>return Err(error)}; let n_ref=&n_value;
    let seed_constructed=natural_from_canonical_limbs(seed,token); let seed_value=match seed_constructed {Ok(seed_value)=>seed_value,Err(error)=>return Err(error)}; let seed_ref=&seed_value;
    let planned=natural_sqrt_rem_capacity(n_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (s_capacity,r_capacity,c_capacity)=capacities;
    let s_capacity_ref=&s_capacity; let r_capacity_ref=&r_capacity; let c_capacity_ref=&c_capacity;
    let s_slots=s_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(s_slots); let s_slot_count=match checked {Some(s_slot_count)=>s_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_slot_count=match checked {Some(r_slot_count)=>r_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(s_slot_count,r_slot_count); let output_count=match checked {Some(output_count)=>output_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(output_count); let output_layout=match layout_planned {Ok(output_layout)=>output_layout,Err(error)=>return Err(error)}; let scratch_layout=c_capacity_ref.allocation_layout();
    let output_layout_ref=&output_layout; let scratch_layout_ref=&scratch_layout; let output_payload=output_layout_ref.allocation_bytes(); let scratch_payload=scratch_layout_ref.allocation_bytes();
    checked=checked_add(output_payload,scratch_payload); let payload=match checked {Some(payload)=>payload,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=const {phase_cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_threshold(ledger_ref,n_ref,seed_ref,s_capacity_ref,r_capacity_ref,c_capacity_ref,output_layout,scratch_layout,state,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}

/// 实际借入片与state计B，两完整布局计D；E为完整本父链加max(M,K)。
/// 全部受检准备后创建账目，业务归还两owner后唯一finish；外Err不伪造snapshot。
/// O(1)准备控制，N位业务O(N²)位工作，无共享写、借用逃逸或清理分配。
pub(in crate::contract::square_root::resource) fn shift2_round_trip(n:&[u32],seed:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let n_len=n.len();
    let seed_len=seed.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(n_len); let n_count=match checked {Some(n_count)=>n_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(seed_len); let seed_count=match checked {Some(seed_count)=>seed_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(n_count,seed_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let n_constructed=natural_from_canonical_limbs(n,token); let n_value=match n_constructed {Ok(n_value)=>n_value,Err(error)=>return Err(error)}; let n_ref=&n_value;
    let seed_constructed=natural_from_canonical_limbs(seed,token); let seed_value=match seed_constructed {Ok(seed_value)=>seed_value,Err(error)=>return Err(error)}; let seed_ref=&seed_value;
    let planned=natural_sqrt_rem_capacity(n_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (s_capacity,r_capacity,c_capacity)=capacities;
    let s_capacity_ref=&s_capacity; let r_capacity_ref=&r_capacity; let c_capacity_ref=&c_capacity;
    let s_slots=s_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(s_slots); let s_slot_count=match checked {Some(s_slot_count)=>s_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_slot_count=match checked {Some(r_slot_count)=>r_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(s_slot_count,r_slot_count); let output_count=match checked {Some(output_count)=>output_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(output_count); let output_layout=match layout_planned {Ok(output_layout)=>output_layout,Err(error)=>return Err(error)}; let scratch_layout=c_capacity_ref.allocation_layout();
    let output_layout_ref=&output_layout; let scratch_layout_ref=&scratch_layout; let output_payload=output_layout_ref.allocation_bytes(); let scratch_payload=scratch_layout_ref.allocation_bytes();
    checked=checked_add(output_payload,scratch_payload); let payload=match checked {Some(payload)=>payload,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=const {phase_cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_shift2(ledger_ref,n_ref,seed_ref,s_capacity_ref,r_capacity_ref,c_capacity_ref,output_layout,scratch_layout,state,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}

/// 实际借入片与state计B，两完整布局计D；E为完整本父链加max(M,K)。
/// 全部受检准备后创建账目，业务归还两owner后唯一finish；外Err不伪造snapshot。
/// O(1)准备控制，N位业务O(N²)位工作，无共享写、借用逃逸或清理分配。
pub(in crate::contract::square_root::resource) fn compare_round_trip(n:&[u32],seed:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let n_len=n.len();
    let seed_len=seed.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(n_len); let n_count=match checked {Some(n_count)=>n_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(seed_len); let seed_count=match checked {Some(seed_count)=>seed_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(n_count,seed_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let n_constructed=natural_from_canonical_limbs(n,token); let n_value=match n_constructed {Ok(n_value)=>n_value,Err(error)=>return Err(error)}; let n_ref=&n_value;
    let seed_constructed=natural_from_canonical_limbs(seed,token); let seed_value=match seed_constructed {Ok(seed_value)=>seed_value,Err(error)=>return Err(error)}; let seed_ref=&seed_value;
    let planned=natural_sqrt_rem_capacity(n_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (s_capacity,r_capacity,c_capacity)=capacities;
    let s_capacity_ref=&s_capacity; let r_capacity_ref=&r_capacity; let c_capacity_ref=&c_capacity;
    let s_slots=s_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(s_slots); let s_slot_count=match checked {Some(s_slot_count)=>s_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_slot_count=match checked {Some(r_slot_count)=>r_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(s_slot_count,r_slot_count); let output_count=match checked {Some(output_count)=>output_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(output_count); let output_layout=match layout_planned {Ok(output_layout)=>output_layout,Err(error)=>return Err(error)}; let scratch_layout=c_capacity_ref.allocation_layout();
    let output_layout_ref=&output_layout; let scratch_layout_ref=&scratch_layout; let output_payload=output_layout_ref.allocation_bytes(); let scratch_payload=scratch_layout_ref.allocation_bytes();
    checked=checked_add(output_payload,scratch_payload); let payload=match checked {Some(payload)=>payload,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=const {phase_cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_compare(ledger_ref,n_ref,seed_ref,s_capacity_ref,r_capacity_ref,c_capacity_ref,output_layout,scratch_layout,state,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}

/// 实际借入片与state计B，两完整布局计D；E为完整本父链加max(M,K)。
/// 全部受检准备后创建账目，业务归还两owner后唯一finish；外Err不伪造snapshot。
/// O(1)准备控制，N位业务O(N²)位工作，无共享写、借用逃逸或清理分配。
pub(in crate::contract::square_root::resource) fn sub_round_trip(n:&[u32],seed:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let n_len=n.len();
    let seed_len=seed.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(n_len); let n_count=match checked {Some(n_count)=>n_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(seed_len); let seed_count=match checked {Some(seed_count)=>seed_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(n_count,seed_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let n_constructed=natural_from_canonical_limbs(n,token); let n_value=match n_constructed {Ok(n_value)=>n_value,Err(error)=>return Err(error)}; let n_ref=&n_value;
    let seed_constructed=natural_from_canonical_limbs(seed,token); let seed_value=match seed_constructed {Ok(seed_value)=>seed_value,Err(error)=>return Err(error)}; let seed_ref=&seed_value;
    let planned=natural_sqrt_rem_capacity(n_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (s_capacity,r_capacity,c_capacity)=capacities;
    let s_capacity_ref=&s_capacity; let r_capacity_ref=&r_capacity; let c_capacity_ref=&c_capacity;
    let s_slots=s_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(s_slots); let s_slot_count=match checked {Some(s_slot_count)=>s_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_slot_count=match checked {Some(r_slot_count)=>r_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(s_slot_count,r_slot_count); let output_count=match checked {Some(output_count)=>output_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(output_count); let output_layout=match layout_planned {Ok(output_layout)=>output_layout,Err(error)=>return Err(error)}; let scratch_layout=c_capacity_ref.allocation_layout();
    let output_layout_ref=&output_layout; let scratch_layout_ref=&scratch_layout; let output_payload=output_layout_ref.allocation_bytes(); let scratch_payload=scratch_layout_ref.allocation_bytes();
    checked=checked_add(output_payload,scratch_payload); let payload=match checked {Some(payload)=>payload,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=const {phase_cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_sub(ledger_ref,n_ref,seed_ref,s_capacity_ref,r_capacity_ref,c_capacity_ref,output_layout,scratch_layout,state,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}

/// 实际借入片与state计B，两完整布局计D；E为完整本父链加max(M,K)。
/// 全部受检准备后创建账目，业务归还两owner后唯一finish；外Err不伪造snapshot。
/// O(1)准备控制，N位业务O(N²)位工作，无共享写、借用逃逸或清理分配。
pub(in crate::contract::square_root::resource) fn root_shift_round_trip(n:&[u32],seed:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let n_len=n.len();
    let seed_len=seed.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(n_len); let n_count=match checked {Some(n_count)=>n_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(seed_len); let seed_count=match checked {Some(seed_count)=>seed_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(n_count,seed_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let n_constructed=natural_from_canonical_limbs(n,token); let n_value=match n_constructed {Ok(n_value)=>n_value,Err(error)=>return Err(error)}; let n_ref=&n_value;
    let seed_constructed=natural_from_canonical_limbs(seed,token); let seed_value=match seed_constructed {Ok(seed_value)=>seed_value,Err(error)=>return Err(error)}; let seed_ref=&seed_value;
    let planned=natural_sqrt_rem_capacity(n_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (s_capacity,r_capacity,c_capacity)=capacities;
    let s_capacity_ref=&s_capacity; let r_capacity_ref=&r_capacity; let c_capacity_ref=&c_capacity;
    let s_slots=s_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(s_slots); let s_slot_count=match checked {Some(s_slot_count)=>s_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_slot_count=match checked {Some(r_slot_count)=>r_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(s_slot_count,r_slot_count); let output_count=match checked {Some(output_count)=>output_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(output_count); let output_layout=match layout_planned {Ok(output_layout)=>output_layout,Err(error)=>return Err(error)}; let scratch_layout=c_capacity_ref.allocation_layout();
    let output_layout_ref=&output_layout; let scratch_layout_ref=&scratch_layout; let output_payload=output_layout_ref.allocation_bytes(); let scratch_payload=scratch_layout_ref.allocation_bytes();
    checked=checked_add(output_payload,scratch_payload); let payload=match checked {Some(payload)=>payload,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=const {phase_cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_root_shift(ledger_ref,n_ref,seed_ref,s_capacity_ref,r_capacity_ref,c_capacity_ref,output_layout,scratch_layout,state,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}

/// 实际借入片与state计B，两完整布局计D；E为完整本父链加max(M,K)。
/// 全部受检准备后创建账目，业务归还两owner后唯一finish；外Err不伪造snapshot。
/// O(1)准备控制，N位业务O(N²)位工作，无共享写、借用逃逸或清理分配。
pub(in crate::contract::square_root::resource) fn finish_round_trip(n:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let n_len=n.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(n_len); let n_count=match checked {Some(n_count)=>n_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(n_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let n_constructed=natural_from_canonical_limbs(n,token); let n_value=match n_constructed {Ok(n_value)=>n_value,Err(error)=>return Err(error)}; let n_ref=&n_value;
    let planned=natural_sqrt_rem_capacity(n_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (s_capacity,r_capacity,c_capacity)=capacities;
    let s_capacity_ref=&s_capacity; let r_capacity_ref=&r_capacity; let c_capacity_ref=&c_capacity;
    let s_slots=s_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(s_slots); let s_slot_count=match checked {Some(s_slot_count)=>s_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_slot_count=match checked {Some(r_slot_count)=>r_slot_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(s_slot_count,r_slot_count); let output_count=match checked {Some(output_count)=>output_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(output_count); let output_layout=match layout_planned {Ok(output_layout)=>output_layout,Err(error)=>return Err(error)}; let scratch_layout=c_capacity_ref.allocation_layout();
    let output_layout_ref=&output_layout; let scratch_layout_ref=&scratch_layout; let output_payload=output_layout_ref.allocation_bytes(); let scratch_payload=scratch_layout_ref.allocation_bytes();
    checked=checked_add(output_payload,scratch_payload); let payload=match checked {Some(payload)=>payload,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=const {phase_cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_finish(ledger_ref,n_ref,s_capacity_ref,r_capacity_ref,c_capacity_ref,output_layout,scratch_layout,state,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}
