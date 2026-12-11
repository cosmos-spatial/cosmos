//! 完整外层准备，逐项受检B/E/D；无公共准备tuple或运行模式。
use core::mem::size_of;
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result,checked::{checked_usize_to_u64,checked_add,checked_mul,checked_sub}};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{ResourceLedger,two_buffer_control_cost,resource_entry_control_cost};
use crate::{natural_from_canonical_limbs,natural_div_rem_capacity,common::observe};
use crate::contract::resource::finish::finish;
use super::super::{phase_cost,host::Out};
use super::fill::run_fill;
use super::clear::run_clear;
use super::shift::run_shift;
use super::compare::run_compare;
use super::sub::run_sub;
use super::commit::run_commit;
use super::finish::run_finish;
/// 真实输入片与独立state计B，完整合并owner计D；E=本父链+Runtime。
/// 准备失败外Err，无伪快照；业务父归还存储后唯一finish执行seal及末取消。
/// 输入只读且范围不交，结果不逃逸；O(1)控制准备，无申请或共享可写状态。
pub(in crate::contract::division::resource) fn fill_round_trip(u:&[u32],d:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let nu=u.len(); let nd=d.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(nu); let u_count=match checked {Some(u_count)=>u_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(nd); let d_count=match checked {Some(d_count)=>d_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(u_count,d_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let u_constructed=natural_from_canonical_limbs(u,token); let u_value=match u_constructed {Ok(u_value)=>u_value,Err(error)=>return Err(error)}; let u_ref=&u_value;
    let d_constructed=natural_from_canonical_limbs(d,token); let d_value=match d_constructed {Ok(d_value)=>d_value,Err(error)=>return Err(error)}; let d_ref=&d_value;
    let planned=natural_div_rem_capacity(u_ref,d_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (q_capacity,r_capacity)=capacities;
    let q_capacity_ref=&q_capacity; let r_capacity_ref=&r_capacity; let q_slots=q_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(q_slots); let q_count=match checked {Some(q_count)=>q_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_count=match checked {Some(r_count)=>r_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(q_count,r_count); let total_capacity=match checked {Some(total_capacity)=>total_capacity,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(total_capacity); let layout=match layout_planned {Ok(layout)=>layout,Err(error)=>return Err(error)};
    let layout_ref=&layout; let payload=layout_ref.allocation_bytes();
    checked=const {phase_cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_fill(ledger_ref,layout,state,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}
/// 真实输入片与独立state计B，完整合并owner计D；E=本父链+Runtime。
/// 准备失败外Err，无伪快照；业务父归还存储后唯一finish执行seal及末取消。
/// 输入只读且范围不交，结果不逃逸；O(1)控制准备，无申请或共享可写状态。
pub(in crate::contract::division::resource) fn clear_round_trip(u:&[u32],d:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let nu=u.len(); let nd=d.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(nu); let u_count=match checked {Some(u_count)=>u_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(nd); let d_count=match checked {Some(d_count)=>d_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(u_count,d_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let u_constructed=natural_from_canonical_limbs(u,token); let u_value=match u_constructed {Ok(u_value)=>u_value,Err(error)=>return Err(error)}; let u_ref=&u_value;
    let d_constructed=natural_from_canonical_limbs(d,token); let d_value=match d_constructed {Ok(d_value)=>d_value,Err(error)=>return Err(error)}; let d_ref=&d_value;
    let planned=natural_div_rem_capacity(u_ref,d_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (q_capacity,r_capacity)=capacities;
    let q_capacity_ref=&q_capacity; let r_capacity_ref=&r_capacity; let q_slots=q_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(q_slots); let q_count=match checked {Some(q_count)=>q_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_count=match checked {Some(r_count)=>r_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(q_count,r_count); let total_capacity=match checked {Some(total_capacity)=>total_capacity,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(total_capacity); let layout=match layout_planned {Ok(layout)=>layout,Err(error)=>return Err(error)};
    let layout_ref=&layout; let payload=layout_ref.allocation_bytes();
    checked=const {phase_cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_clear(ledger_ref,u_ref,d_ref,q_capacity_ref,r_capacity_ref,layout,state,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}
/// 真实输入片与独立state计B，完整合并owner计D；E=本父链+Runtime。
/// 准备失败外Err，无伪快照；业务父归还存储后唯一finish执行seal及末取消。
/// 输入只读且范围不交，结果不逃逸；O(1)控制准备，无申请或共享可写状态。
pub(in crate::contract::division::resource) fn shift_round_trip(u:&[u32],d:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let nu=u.len(); let nd=d.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(nu); let u_count=match checked {Some(u_count)=>u_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(nd); let d_count=match checked {Some(d_count)=>d_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(u_count,d_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let u_constructed=natural_from_canonical_limbs(u,token); let u_value=match u_constructed {Ok(u_value)=>u_value,Err(error)=>return Err(error)}; let u_ref=&u_value;
    let d_constructed=natural_from_canonical_limbs(d,token); let d_value=match d_constructed {Ok(d_value)=>d_value,Err(error)=>return Err(error)}; let d_ref=&d_value;
    let planned=natural_div_rem_capacity(u_ref,d_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (q_capacity,r_capacity)=capacities;
    let q_capacity_ref=&q_capacity; let r_capacity_ref=&r_capacity; let q_slots=q_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(q_slots); let q_count=match checked {Some(q_count)=>q_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_count=match checked {Some(r_count)=>r_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(q_count,r_count); let total_capacity=match checked {Some(total_capacity)=>total_capacity,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(total_capacity); let layout=match layout_planned {Ok(layout)=>layout,Err(error)=>return Err(error)};
    let layout_ref=&layout; let payload=layout_ref.allocation_bytes();
    checked=const {phase_cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_shift(ledger_ref,u_ref,d_ref,q_capacity_ref,r_capacity_ref,layout,state,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}
/// 真实输入片与独立state计B，完整合并owner计D；E=本父链+Runtime。
/// 准备失败外Err，无伪快照；业务父归还存储后唯一finish执行seal及末取消。
/// 输入只读且范围不交，结果不逃逸；O(1)控制准备，无申请或共享可写状态。
pub(in crate::contract::division::resource) fn compare_round_trip(u:&[u32],d:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let nu=u.len(); let nd=d.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(nu); let u_count=match checked {Some(u_count)=>u_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(nd); let d_count=match checked {Some(d_count)=>d_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(u_count,d_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let u_constructed=natural_from_canonical_limbs(u,token); let u_value=match u_constructed {Ok(u_value)=>u_value,Err(error)=>return Err(error)}; let u_ref=&u_value;
    let d_constructed=natural_from_canonical_limbs(d,token); let d_value=match d_constructed {Ok(d_value)=>d_value,Err(error)=>return Err(error)}; let d_ref=&d_value;
    let planned=natural_div_rem_capacity(u_ref,d_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (q_capacity,r_capacity)=capacities;
    let q_capacity_ref=&q_capacity; let r_capacity_ref=&r_capacity; let q_slots=q_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(q_slots); let q_count=match checked {Some(q_count)=>q_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_count=match checked {Some(r_count)=>r_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(q_count,r_count); let total_capacity=match checked {Some(total_capacity)=>total_capacity,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(total_capacity); let layout=match layout_planned {Ok(layout)=>layout,Err(error)=>return Err(error)};
    let layout_ref=&layout; let payload=layout_ref.allocation_bytes();
    checked=const {phase_cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_compare(ledger_ref,u_ref,d_ref,q_capacity_ref,r_capacity_ref,layout,state,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}
/// 真实输入片与独立state计B，完整合并owner计D；E=本父链+Runtime。
/// 准备失败外Err，无伪快照；业务父归还存储后唯一finish执行seal及末取消。
/// 输入只读且范围不交，结果不逃逸；O(1)控制准备，无申请或共享可写状态。
pub(in crate::contract::division::resource) fn sub_round_trip(u:&[u32],d:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let nu=u.len(); let nd=d.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(nu); let u_count=match checked {Some(u_count)=>u_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(nd); let d_count=match checked {Some(d_count)=>d_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(u_count,d_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let u_constructed=natural_from_canonical_limbs(u,token); let u_value=match u_constructed {Ok(u_value)=>u_value,Err(error)=>return Err(error)}; let u_ref=&u_value;
    let d_constructed=natural_from_canonical_limbs(d,token); let d_value=match d_constructed {Ok(d_value)=>d_value,Err(error)=>return Err(error)}; let d_ref=&d_value;
    let planned=natural_div_rem_capacity(u_ref,d_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (q_capacity,r_capacity)=capacities;
    let q_capacity_ref=&q_capacity; let r_capacity_ref=&r_capacity; let q_slots=q_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(q_slots); let q_count=match checked {Some(q_count)=>q_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_count=match checked {Some(r_count)=>r_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(q_count,r_count); let total_capacity=match checked {Some(total_capacity)=>total_capacity,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(total_capacity); let layout=match layout_planned {Ok(layout)=>layout,Err(error)=>return Err(error)};
    let layout_ref=&layout; let payload=layout_ref.allocation_bytes();
    checked=const {phase_cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_sub(ledger_ref,u_ref,d_ref,q_capacity_ref,r_capacity_ref,layout,state,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}
/// 真实输入片与独立state计B，完整合并owner计D；E=本父链+Runtime。
/// 准备失败外Err，无伪快照；业务父归还存储后唯一finish执行seal及末取消。
/// 输入只读且范围不交，结果不逃逸；O(1)控制准备，无申请或共享可写状态。
pub(in crate::contract::division::resource) fn commit_round_trip(u:&[u32],d:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let nu=u.len(); let nd=d.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(nu); let u_count=match checked {Some(u_count)=>u_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(nd); let d_count=match checked {Some(d_count)=>d_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(u_count,d_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let u_constructed=natural_from_canonical_limbs(u,token); let u_value=match u_constructed {Ok(u_value)=>u_value,Err(error)=>return Err(error)}; let u_ref=&u_value;
    let d_constructed=natural_from_canonical_limbs(d,token); let d_value=match d_constructed {Ok(d_value)=>d_value,Err(error)=>return Err(error)}; let d_ref=&d_value;
    let planned=natural_div_rem_capacity(u_ref,d_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (q_capacity,r_capacity)=capacities;
    let q_capacity_ref=&q_capacity; let r_capacity_ref=&r_capacity; let q_slots=q_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(q_slots); let q_count=match checked {Some(q_count)=>q_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_count=match checked {Some(r_count)=>r_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(q_count,r_count); let total_capacity=match checked {Some(total_capacity)=>total_capacity,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(total_capacity); let layout=match layout_planned {Ok(layout)=>layout,Err(error)=>return Err(error)};
    let layout_ref=&layout; let payload=layout_ref.allocation_bytes();
    checked=const {phase_cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_commit(ledger_ref,u_ref,d_ref,q_capacity_ref,r_capacity_ref,layout,state,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}
/// 真实输入片与独立state计B，完整合并owner计D；E=本父链+Runtime。
/// 准备失败外Err，无伪快照；业务父归还存储后唯一finish执行seal及末取消。
/// 输入只读且范围不交，结果不逃逸；O(1)控制准备，无申请或共享可写状态。
pub(in crate::contract::division::resource) fn finish_round_trip(u:&[u32],d:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let nu=u.len(); let nd=d.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(nu); let u_count=match checked {Some(u_count)=>u_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(nd); let d_count=match checked {Some(d_count)=>d_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(u_count,d_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let u_constructed=natural_from_canonical_limbs(u,token); let u_value=match u_constructed {Ok(u_value)=>u_value,Err(error)=>return Err(error)}; let u_ref=&u_value;
    let d_constructed=natural_from_canonical_limbs(d,token); let d_value=match d_constructed {Ok(d_value)=>d_value,Err(error)=>return Err(error)}; let d_ref=&d_value;
    let planned=natural_div_rem_capacity(u_ref,d_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (q_capacity,r_capacity)=capacities;
    let q_capacity_ref=&q_capacity; let r_capacity_ref=&r_capacity; let q_slots=q_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(q_slots); let q_count=match checked {Some(q_count)=>q_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_count=match checked {Some(r_count)=>r_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(q_count,r_count); let total_capacity=match checked {Some(total_capacity)=>total_capacity,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(total_capacity); let layout=match layout_planned {Ok(layout)=>layout,Err(error)=>return Err(error)};
    let layout_ref=&layout; let payload=layout_ref.allocation_bytes();
    checked=const {phase_cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_finish(ledger_ref,u_ref,d_ref,q_capacity_ref,r_capacity_ref,layout,state,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}
