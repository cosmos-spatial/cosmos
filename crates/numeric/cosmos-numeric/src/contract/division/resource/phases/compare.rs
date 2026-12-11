//! compare阶段的真实受测段；断言和取消请求只在调用段之间。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,div_rem_capacity::check_div_outputs};
use super::super::split::split_outputs;
use crate::{div_rem_work::divide_work,div_rem_shift::shift_div_remainder_step};
use crate::compare_step::compare_step;
/// 单owner完整D保持到实际释放，取消后立即结束，不消费或恢复半成品。
/// 内部段≤256字/对，整体初始化O(target)，控制额外O(1)，无共享可写状态/借用逃逸。
pub(super) fn run_compare(ledger:&ResourceLedger,u:&NaturalRef<'_>,d:&NaturalRef<'_>,q_capacity:&NaturalCapacity,r_capacity:&NaturalCapacity,layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<Ordering> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout); let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner; let mut loan=owner_ref.loan(); let layout_ref=&layout; let target=layout_ref.capacity();
    let fill_loan=&mut loan; let filled=fill_loan.fill_to(target,u32::MAX,cancel); match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_loan=&loan; let filled_len=read_loan.len(); let inconsistent=filled_len!=target; if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let write_loan=&mut loan; let output=write_loan.as_mut_slice(); let partition_output=&mut *output; let partitioned=split_outputs(partition_output,q_capacity,r_capacity);
    let parts=match partitioned {Ok(parts)=>parts,Err(error)=>return Err(error)}; let (q_output,r_output)=parts;
    let q_preflight=&*q_output; let r_preflight=&*r_output; let checked=check_div_outputs(u,d,q_preflight,r_preflight,q_capacity,r_capacity);
    let validated=match checked {Ok(validated)=>validated,Err(error)=>return Err(error)}; let (q_max,r_max,q_work,r_work)=validated;
    assert!(q_max>=1); assert!(r_max>=1);
    assert_eq!((q_work,r_work),(257,258));
    let work_option=None; let work_r=&mut *r_output; let worked=divide_work(u,d,work_option,work_r,r_work,cancel); let counts=match worked {Ok(counts)=>counts,Err(error)=>return Err(error)}; let (seed_q_used,mut r_used)=counts; assert_eq!(seed_q_used,0); assert!(q_output.iter().all(|&x|x==u32::MAX));
    assert_eq!(r_used,257);
    r_used=0; let mut shift_next=0; let mut shift_carry=1;
    loop {let shift_output=&mut *r_output; let shift_next_ref=&mut shift_next; let shift_carry_ref=&mut shift_carry; let shift_used_ref=&mut r_used;
        let shifted=shift_div_remainder_step(shift_output,r_work,shift_next_ref,shift_carry_ref,shift_used_ref,cancel); let shift_done=match shifted {Ok(shift_done)=>shift_done,Err(error)=>return Err(error)}; if shift_done {break;}
    }
    let bad_shift_carry=shift_carry!=0; if bad_shift_carry {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    assert_eq!(r_used,257); assert_eq!(r_output[257],0);
    let divisor_limbs=d.limbs(); let compare_view=&*r_output; let range=..r_used; let found=compare_view.get(range); let prefix=match found {Some(prefix)=>prefix,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
    let mut compare_next=r_used; let mut next_ref=&mut compare_next; let mut compared=compare_step(prefix,divisor_limbs,next_ref,cancel); let outcome=match compared {Ok(outcome)=>outcome,Err(error)=>return Err(error)};
    assert_eq!(outcome,None); assert_eq!(compare_next,1); state.request_cancel(); next_ref=&mut compare_next; compared=compare_step(prefix,divisor_limbs,next_ref,cancel);
    assert_eq!(compare_next,1); match compared {Err(error)=>Err(error),Ok(_)=>panic!("比较取消不得产生次序")}
}
