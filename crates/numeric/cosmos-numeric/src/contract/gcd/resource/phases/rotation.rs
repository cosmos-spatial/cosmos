//! 完整外层：真实B、两完整D及C+max(M+额外Loan,Krt)逐项受检；不代机器栈。
use core::mem::size_of;
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result,checked::{checked_usize_to_u64,checked_add,checked_mul,checked_sub}};
use cosmos_memory::{BufferLayout,LoanBuffer};
use cosmos_runtime::{ResourceLedger,two_buffer_control_cost,resource_entry_control_cost};
use crate::{natural_from_canonical_limbs,natural_gcd_capacity,common::observe};
use crate::contract::resource::finish::finish;
use super::super::{phase_cost,host::Out};
/// 两片实际不交输入与独立state计B，全部借用/Loan/owner结束并归还后唯一finish。
/// 准备失败外Err不伪造快照；原业务错/封账优先/仅成功末取消保持。
/// O(1)控制准备，业务O(K³)，无借用逃逸或共享写。
pub(in crate::contract::gcd::resource) fn rotation_round_trip(left:&[u32],right:&[u32],state:&CancellationState,reserve_shortfall:u64)->Result<Out> {
    let token=state.token(); let observed=observe(token); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let nl=left.len(); let nr=right.len();
    let element_size=size_of::<u32>(); let state_size=size_of::<CancellationState>();
    let mut checked=checked_usize_to_u64(nl); let left_count=match checked {Some(left_count)=>left_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(nr); let right_count=match checked {Some(right_count)=>right_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};

    checked=checked_usize_to_u64(element_size); let element_bytes=match checked {Some(element_bytes)=>element_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_usize_to_u64(state_size); let state_bytes=match checked {Some(state_bytes)=>state_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(left_count,right_count); let total_count=match checked {Some(total_count)=>total_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(total_count,element_bytes); let array_bytes=match checked {Some(array_bytes)=>array_bytes,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_add(array_bytes,state_bytes); let borrowed=match checked {Some(borrowed)=>borrowed,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let left_constructed=natural_from_canonical_limbs(left,token); let left_value=match left_constructed {Ok(left_value)=>left_value,Err(error)=>return Err(error)}; let left_ref=&left_value;
    let right_constructed=natural_from_canonical_limbs(right,token); let right_value=match right_constructed {Ok(right_value)=>right_value,Err(error)=>return Err(error)}; let right_ref=&right_value;

    let planned=natural_gcd_capacity(left_ref,right_ref); let capacities=match planned {Ok(capacities)=>capacities,Err(error)=>return Err(error)}; let (g_capacity,scratch_capacity)=capacities;
    let g_capacity_ref=&g_capacity; let scratch_capacity_ref=&scratch_capacity;
    let g_layout=g_capacity_ref.allocation_layout(); let scratch_slots=scratch_capacity_ref.limb_capacity();
    checked=checked_usize_to_u64(scratch_slots); let scratch_count=match checked {Some(scratch_count)=>scratch_count,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=checked_mul(scratch_count,3); let scratch_total=match checked {Some(scratch_total)=>scratch_total,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let scratch_planned=BufferLayout::<u32>::for_capacity(scratch_total); let scratch_layout=match scratch_planned {Ok(scratch_layout)=>scratch_layout,Err(error)=>return Err(error)};
    let g_layout_ref=&g_layout; let scratch_layout_ref=&scratch_layout; let g_payload=g_layout_ref.allocation_bytes(); let scratch_payload=scratch_layout_ref.allocation_bytes();
    checked=checked_add(g_payload,scratch_payload); let payload=match checked {Some(payload)=>payload,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    checked=const {phase_cost::static_control()}; let static_control=match checked {Some(static_control)=>static_control,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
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
    let run_result=run_rotation(ledger_ref,left_ref,right_ref,g_capacity_ref,scratch_capacity_ref,g_layout,scratch_layout,state,token);

    let finished=finish(ledger_ref,run_result,token); Ok(finished)
}

use core::cmp::Ordering;
use cosmos_foundation::CancellationToken;
use cosmos_memory::Building;
use cosmos_runtime::BudgetedBuffer;
use crate::{NaturalRef,NaturalCapacity,gcd_capacity::check_gcd_outputs};
use super::super::split::split_scratch;
use crate::{gcd_copy::copy_gcd_limbs,gcd_prefix::gcd_prefix,gcd_remainder::gcd_remainder,gcd_work::gcd_work};
/// 完整owner/Loan及跨段对象保持计费，真实受测段之间请求取消。
/// Err立即退出，全部视图/Loan结束后owner实际归还再退账；不续跑或签发半成品。
/// 业务长段≤256字观察，整体O(K³+target)，控制额外O(1)，无清理分配或共享写。
fn run_rotation(ledger:&ResourceLedger,left:&NaturalRef<'_>,right:&NaturalRef<'_>,g_capacity:&NaturalCapacity,scratch_capacity:&NaturalCapacity,g_layout:BufferLayout<u32>,scratch_layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<Ordering> {
    let g_allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,g_layout); let mut g_owner=match g_allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let g_owner_ref=&mut g_owner; let mut g_loan=g_owner_ref.loan(); let g_layout_ref=&g_layout; let g_target=g_layout_ref.capacity();
    let g_fill_loan=&mut g_loan; let g_filled=g_fill_loan.fill_to(g_target,u32::MAX,cancel); match g_filled {Ok(())=>(),Err(error)=>return Err(error)}
    let g_read_loan=&g_loan; let g_filled_len=g_read_loan.len(); let g_inconsistent=g_filled_len!=g_target; if g_inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let g_write_loan=&mut g_loan; let g_output=g_write_loan.as_mut_slice();
    let scratch_allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,scratch_layout); let mut scratch_owner=match scratch_allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let scratch_owner_ref=&mut scratch_owner; let mut scratch_loan=scratch_owner_ref.loan(); let scratch_layout_ref=&scratch_layout; let scratch_target=scratch_layout_ref.capacity();
    let scratch_fill_loan=&mut scratch_loan; let scratch_filled=scratch_fill_loan.fill_to(scratch_target,u32::MAX,cancel); match scratch_filled {Ok(())=>(),Err(error)=>return Err(error)}
    let scratch_read_loan=&scratch_loan; let scratch_filled_len=scratch_read_loan.len(); let scratch_inconsistent=scratch_filled_len!=scratch_target; if scratch_inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let scratch_write_loan=&mut scratch_loan; let scratch_output=scratch_write_loan.as_mut_slice();
    let partition_view=&mut *scratch_output; let partitioned=split_scratch(partition_view,scratch_capacity);
    let parts=match partitioned {Ok(parts)=>parts,Err(error)=>return Err(error)}; let (x_output,y_output,r_output)=parts;
    let g_preflight:&[u32]=g_output; let x_preflight:&[u32]=x_output; let y_preflight:&[u32]=y_output; let r_preflight:&[u32]=r_output;
    let checked=check_gcd_outputs(left,right,g_preflight,x_preflight,y_preflight,r_preflight,g_capacity,scratch_capacity);
    let validated=match checked {Ok(validated)=>validated,Err(error)=>return Err(error)}; let (value_bits,_output_max_bits)=validated;
    let left_limbs=left.limbs(); let right_limbs=right.limbs();
    let x_copy=&mut *x_output; let copied_x=copy_gcd_limbs(left_limbs,x_copy,cancel); let mut x_used=match copied_x {Ok(x_used)=>x_used,Err(error)=>return Err(error)};
    let y_copy=&mut *y_output; let copied_y=copy_gcd_limbs(right_limbs,y_copy,cancel); let mut y_used=match copied_y {Ok(y_used)=>y_used,Err(error)=>return Err(error)};
    let mut x_role=x_output; let mut y_role=y_output; let mut r_role=r_output;
    let remainder_result={
        let x_view:&[u32]=x_role; let y_view:&[u32]=y_role;
        let x_constructed=gcd_prefix(x_view,x_used,value_bits,cancel); let x_value=match x_constructed {Ok(x_value)=>x_value,Err(error)=>return Err(error)}; let x_ref=&x_value;
        let y_constructed=gcd_prefix(y_view,y_used,value_bits,cancel); let y_value=match y_constructed {Ok(y_value)=>y_value,Err(error)=>return Err(error)}; let y_ref=&y_value;
        let remainder_output=&mut *r_role; let computed=gcd_remainder(x_ref,y_ref,remainder_output,scratch_capacity,cancel); computed
    };
    let new_used=match remainder_result {Ok(new_used)=>new_used,Err(error)=>return Err(error)};
    assert_eq!(new_used,1); assert_eq!(r_role[0],0xffff_fffd);
    let old_x=x_role; x_role=y_role; y_role=r_role; r_role=old_x; x_used=y_used; y_used=new_used;
    assert_eq!((x_role.len(),y_role.len(),r_role.len()),(2,2,2));
    state.request_cancel(); let resume_x=&mut *x_role; let resume_y=&mut *y_role; let resume_r=&mut *r_role;
    let resumed=gcd_work(resume_x,resume_y,resume_r,x_used,y_used,value_bits,scratch_capacity,cancel);
    match resumed {Err(error)=>Err(error),Ok(_)=>panic!("轮转后取消不得成功")}
}
