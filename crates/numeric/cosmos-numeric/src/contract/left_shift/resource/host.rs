//! 两真实数值片及独立state的完整入口；只交标量/错误与真实快照。

use core::{cmp::Ordering,mem::size_of};
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result};
use cosmos_foundation::checked::{checked_usize_to_u64,checked_add,checked_mul,checked_sub};
use cosmos_runtime::{ResourceLedger,LedgerSnapshot,two_buffer_control_cost,resource_entry_control_cost};
use crate::{NaturalRef,natural_from_canonical_limbs,natural_shl_capacity,common::observe};
use crate::contract::resource::finish::finish;
use super::{cost,run::run_owned};

pub(super) type Out=(Result<Ordering>,LedgerSnapshot);

/// B只计实际value/expected两片与独立state，完整D来自同一左移容量。
/// E=C_static+max(M03B32,K32)，L=B+E+D、R=L−shortfall，全部受检。
/// 输入/state互不重叠且全程有效。规划/new以前失败外Err，无伪造快照。
/// 只有左移Ok才比较；任何业务出口先真实释放owner再seal，沿旧完成优先。
/// 输出容量m，初始化/计算O(m)，真实单输出O(m)、控制O(1)；无借用逃逸，
/// 没有第二D、隐式扩容或生产编排API。源码对象计量不代机器栈证明。
pub(super) fn shl_round_trip(value:&[u32],shift:u64,expected:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token();
    let observed=observe(token);
    match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let nv=value.len();
    let ne=expected.len();
    let element_size=size_of::<u32>();
    let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(nv);
    let value_count=match checked {Some(value_count)=>value_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(ne);
    let expected_count=match checked {Some(expected_count)=>expected_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(element_size);
    let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size);
    let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(value_count,expected_count);
    let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes);
    let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes);
    let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let value_constructed=natural_from_canonical_limbs(value,token);
    let value_natural=match value_constructed {Ok(value_natural)=>value_natural,Err(error)=>return Err(error)};
    let expected_constructed=natural_from_canonical_limbs(expected,token);
    let expected_value=match expected_constructed {Ok(expected_value)=>expected_value,Err(error)=>return Err(error)};
    let value_ref:&NaturalRef<'_>=&value_natural;
    let expected_ref=&expected_value;
    let planned=natural_shl_capacity(value_ref,shift);
    let capacity=match planned {Ok(capacity)=>capacity,Err(error)=>return Err(error)};
    let capacity_ref=&capacity;
    let layout=capacity_ref.allocation_layout();
    let layout_ref=&layout;
    let payload=layout_ref.allocation_bytes();
    checked=const {cost::static_control()};
    let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let mut query_result=two_buffer_control_cost::<u32>();
    let e03b=match query_result {Ok(e03b)=>e03b,Err(error)=>return Err(error)};
    query_result=resource_entry_control_cost::<u32>();
    let entry=match query_result {Ok(entry)=>entry,Err(error)=>return Err(error)};
    let runtime_larger=e03b>entry;
    let runtime_bound=if runtime_larger {e03b}else{entry};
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
    let run_result=run_owned(ledger_ref,value_ref,shift,expected_ref,capacity_ref,layout,token);
    let finished=finish(ledger_ref,run_result,token);
    Ok(finished)
}
