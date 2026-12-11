use cosmos_foundation::{Error,ErrorCode,Result};
use cosmos_foundation::checked::{checked_add,checked_mul,checked_sub};
use cosmos_index::U64KeySource;
use cosmos_memory::SharedControlLayout;
use cosmos_foundation::CancellationState;
use super::{cost,super::{plan::plan,super::checked::to_u64}};
pub(super) type HostPlan=(u64,u64,u64,u64);

/// B取真实借入全范围；四个D均取实际Layout，完整峰值一次预留。
/// 全部换算、乘加、减法受检，任何规划错误发生在ledger建立前；O(1)，无申请。
pub(super) fn publish_plan<K>(keys:&[u64],source:&U64KeySource<'_,K>,shortfall:u64)->Result<HostPlan>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let key_len=keys.len();
    let element_size=core::mem::size_of::<u64>();
    let state_size=core::mem::size_of::<CancellationState>();
    let mut numeric=to_u64(key_len);
    let key_count=numeric?;
    numeric=to_u64(element_size);
    let element_bytes=numeric?;
    numeric=to_u64(state_size);
    let state_bytes=numeric?;
    let mut checked=checked_mul(key_count,element_bytes);
    numeric=checked.ok_or(size_error);
    let key_bytes=numeric?;
    checked=checked_add(key_bytes,state_bytes);
    numeric=checked.ok_or(size_error);
    let borrowed=numeric?;
    let n=source.len();
    let planned=plan(n);
    let plans=planned?;
    let (temporary,final_layout,scratch)=plans;
    let temporary_ref=&temporary;
    let final_ref=&final_layout;
    let scratch_ref=&scratch;
    let temporary_allocation=temporary_ref.allocation_layout();
    let final_allocation=final_ref.allocation_layout();
    let temporary_allocation_ref=&temporary_allocation;
    let final_allocation_ref=&final_allocation;
    let dt=temporary_allocation_ref.allocation_bytes();
    let df=final_allocation_ref.allocation_bytes();
    let dm=scratch_ref.allocation_bytes();
    let requested_control=SharedControlLayout::<u64>::for_type();
    let control_layout=requested_control?;
    let control_ref=&control_layout;
    let dc=control_ref.allocation_bytes();
    let mut largest=dt;
    let mut larger=dm>largest;
    if larger{largest=dm;}
    larger=dc>largest;
    if larger{largest=dc;}
    checked=checked_add(df,largest);
    numeric=checked.ok_or(size_error);
    let peak=numeric?;
    numeric=cost::publish_cost::<K>();
    let control=numeric?;
    checked=checked_add(borrowed,control);
    numeric=checked.ok_or(size_error);
    let subtotal=numeric?;
    checked=checked_add(subtotal,peak);
    numeric=checked.ok_or(size_error);
    let limit=numeric?;
    checked=checked_sub(limit,shortfall);
    numeric=checked.ok_or(size_error);
    let reserved=numeric?;
    let assembled=(borrowed,control,reserved,limit);
    Ok(assembled)
}
