//! sub阶段的真实受测段；断言和取消请求只在调用段之间。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,div_rem_capacity::check_div_outputs};
use super::super::split::split_outputs;
use crate::{div_rem_work::divide_work,div_rem_shift::shift_div_remainder_step};
use crate::{div_rem_compare::compare_div_remainder,div_rem_sub::sub_div_remainder_step};
/// 单owner完整D保持到实际释放，取消后立即结束，不消费或恢复半成品。
/// 内部段≤256字/对，整体初始化O(target)，控制额外O(1)，无共享可写状态/借用逃逸。
pub(super) fn run_sub(ledger:&ResourceLedger,u:&NaturalRef<'_>,d:&NaturalRef<'_>,q_capacity:&NaturalCapacity,r_capacity:&NaturalCapacity,layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<Ordering> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout); let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner; let mut loan=owner_ref.loan(); let layout_ref=&layout; let target=layout_ref.capacity();
    let fill_loan=&mut loan; let filled=fill_loan.fill_to(target,u32::MAX,cancel); match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_loan=&loan; let filled_len=read_loan.len(); let inconsistent=filled_len!=target; if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let write_loan=&mut loan; let output=write_loan.as_mut_slice(); let partition_output=&mut *output; let partitioned=split_outputs(partition_output,q_capacity,r_capacity);
    let parts=match partitioned {Ok(parts)=>parts,Err(error)=>return Err(error)}; let (q_output,r_output)=parts;
    let q_preflight=&*q_output; let r_preflight=&*r_output; let checked=check_div_outputs(u,d,q_preflight,r_preflight,q_capacity,r_capacity);
    let validated=match checked {Ok(validated)=>validated,Err(error)=>return Err(error)}; let (q_max,r_max,q_work,r_work)=validated;
    assert!(q_max>=1); assert!(r_max>=1);
    assert_eq!((q_work,r_work),(256,257));
    let work_option=None; let work_r=&mut *r_output; let worked=divide_work(u,d,work_option,work_r,r_work,cancel); let counts=match worked {Ok(counts)=>counts,Err(error)=>return Err(error)}; let (seed_q_used,mut r_used)=counts; assert_eq!(seed_q_used,0); assert!(q_output.iter().all(|&x|x==u32::MAX));
    assert_eq!(r_used,256);
    r_used=0; let mut shift_next=0; let mut shift_carry=0;
    loop {let shift_output=&mut *r_output; let shift_next_ref=&mut shift_next; let shift_carry_ref=&mut shift_carry; let shift_used_ref=&mut r_used;
        let shifted=shift_div_remainder_step(shift_output,r_work,shift_next_ref,shift_carry_ref,shift_used_ref,cancel); let shift_done=match shifted {Ok(shift_done)=>shift_done,Err(error)=>return Err(error)}; if shift_done {break;}
    }
    let bad_shift_carry=shift_carry!=0; if bad_shift_carry {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    assert_eq!(r_used,257); let divisor_limbs=d.limbs(); let compare_view=&*r_output; let compared=compare_div_remainder(compare_view,r_used,divisor_limbs,cancel); let order=match compared {Ok(order)=>order,Err(error)=>return Err(error)};
    let bad_order=match order {Ordering::Less=>true,Ordering::Equal=>false,Ordering::Greater=>false}; if bad_order {return Err(Error::new(ErrorCode::InternalInvariantViolation));} assert_eq!(order,Ordering::Greater);
    // 比较共享借用已结束；整个减法起点仅重置一次，后续段沿真实进度。
    r_used=0; let mut sub_next=0; let mut sub_borrow=0;
    let mut sub_output=&mut *r_output; let mut sub_next_ref=&mut sub_next; let mut sub_borrow_ref=&mut sub_borrow; let mut sub_used_ref=&mut r_used;
    let mut subtracted=sub_div_remainder_step(divisor_limbs,sub_output,r_work,sub_next_ref,sub_borrow_ref,sub_used_ref,cancel); let sub_done=match subtracted {Ok(sub_done)=>sub_done,Err(error)=>return Err(error)};
    assert!(!sub_done); assert_eq!((sub_next,sub_borrow,r_used),(256,1,1)); assert_eq!(r_output[0],1); assert!(r_output[1..256].iter().all(|&x|x==0)); assert_eq!(r_output[256],1);
    state.request_cancel(); sub_output=&mut *r_output; sub_next_ref=&mut sub_next; sub_borrow_ref=&mut sub_borrow; sub_used_ref=&mut r_used;
    subtracted=sub_div_remainder_step(divisor_limbs,sub_output,r_work,sub_next_ref,sub_borrow_ref,sub_used_ref,cancel);
    assert_eq!((sub_next,sub_borrow,r_used),(256,1,1)); assert_eq!(r_output[0],1); assert!(r_output[1..256].iter().all(|&x|x==0)); assert_eq!(r_output[256],1);
    match subtracted {Err(error)=>Err(error),Ok(_)=>panic!("减法取消不得完成")}
}
