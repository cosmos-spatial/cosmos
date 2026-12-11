//! 完整外层准备，逐项受检B/E/D；无公共准备tuple或运行模式。
use core::{cmp::Ordering,mem::size_of};
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result,checked::{checked_usize_to_u64,checked_add,checked_mul,checked_sub}};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{ResourceLedger,LedgerSnapshot,two_buffer_control_cost,resource_entry_control_cost};
use crate::{RationalRef,rational_compare_capacity,common::observe};
use crate::contract::resource::finish::finish;
use super::{cost,run::run_owned};
pub(super) type Out=(Result<Ordering>,LedgerSnapshot);
/// 真实输入片与独立state计B，完整合并owner计D；E=本父链+Runtime。
/// 准备失败外Err，无伪快照；业务父归还存储后唯一finish执行seal及末取消。
/// 固定夹具须在规范化借出前记录四数组完整长度，四backing/state互不交。
/// 描述按值移入计H，不再计B；本宿主不接任意外部预算凭据、不包含先前规范化。
/// 零有效片仍计完整backing；准备O(1)，无申请或共享可写状态。
pub(super) fn compare_round_trip(left:RationalRef<'_,'_>,right:RationalRef<'_,'_>,left_num_retained:usize,left_den_retained:usize,right_num_retained:usize,right_den_retained:usize,state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(left_num_retained); let u_count=match checked {Some(u_count)=>u_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(left_den_retained); let d_count=match checked {Some(d_count)=>d_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(right_num_retained); let eq_count=match checked {Some(eq_count)=>eq_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(right_den_retained); let er_count=match checked {Some(er_count)=>er_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(u_count,d_count); let pair_count=match checked {Some(pair_count)=>pair_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(eq_count,er_count); let expected_count=match checked {Some(expected_count)=>expected_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(pair_count,expected_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let left_ref=&left; let right_ref=&right;
    let planned=rational_compare_capacity(left_ref,right_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (q_capacity,r_capacity)=capacities;
    let q_capacity_ref=&q_capacity; let r_capacity_ref=&r_capacity; let q_slots=q_capacity_ref.limb_capacity(); let r_slots=r_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(q_slots); let q_count=match checked {Some(q_count)=>q_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(r_slots); let r_count=match checked {Some(r_count)=>r_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(q_count,r_count); let total_capacity=match checked {Some(total_capacity)=>total_capacity,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let layout_planned=BufferLayout::<u32>::for_capacity(total_capacity); let layout=match layout_planned {Ok(layout)=>layout,Err(error)=>return Err(error)};
    let layout_ref=&layout; let payload=layout_ref.allocation_bytes();
    checked=const {cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>(); let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>(); let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry; let runtime_bound=if runtime_larger {e03b}else{entry};
    checked=checked_add(static_control,runtime_bound); let control=match checked {Some(control)=>control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(borrowed,control); let fixed=match checked {Some(fixed)=>fixed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(fixed,payload); let limit=match checked {Some(limit)=>limit,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_sub(limit,reserve_shortfall); let reserved=match checked {Some(reserved)=>reserved,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let created=ResourceLedger::new(borrowed,control,reserved,limit); let ledger=match created {Ok(ledger)=>ledger,Err(error)=>return Err(error)}; let ledger_ref=&ledger;
    let run_result=run_owned(ledger_ref,left_ref,right_ref,q_capacity_ref,r_capacity_ref,layout,token);
    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}
