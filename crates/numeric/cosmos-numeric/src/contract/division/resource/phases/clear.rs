//! clear阶段的真实受测段；断言和取消请求只在调用段之间。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,div_rem_capacity::check_div_outputs};
use super::super::split::split_outputs;
use crate::div_rem_clear::{clear_div_work,clear_div_step};
/// 单owner完整D保持到实际释放，取消后立即结束，不消费或恢复半成品。
/// 内部段≤256字/对，整体初始化O(target)，控制额外O(1)，无共享可写状态/借用逃逸。
pub(super) fn run_clear(ledger:&ResourceLedger,u:&NaturalRef<'_>,d:&NaturalRef<'_>,q_capacity:&NaturalCapacity,r_capacity:&NaturalCapacity,layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<Ordering> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout); let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner; let mut loan=owner_ref.loan(); let layout_ref=&layout; let target=layout_ref.capacity();
    let fill_loan=&mut loan; let filled=fill_loan.fill_to(target,u32::MAX,cancel); match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_loan=&loan; let filled_len=read_loan.len(); let inconsistent=filled_len!=target; if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let write_loan=&mut loan; let output=write_loan.as_mut_slice(); let partition_output=&mut *output; let partitioned=split_outputs(partition_output,q_capacity,r_capacity);
    let parts=match partitioned {Ok(parts)=>parts,Err(error)=>return Err(error)}; let (q_output,r_output)=parts;
    let q_preflight=&*q_output; let r_preflight=&*r_output; let checked=check_div_outputs(u,d,q_preflight,r_preflight,q_capacity,r_capacity);
    let validated=match checked {Ok(validated)=>validated,Err(error)=>return Err(error)}; let (q_max,r_max,q_work,r_work)=validated;
    assert!(q_max>=1); assert!(r_max>=1);
    assert_eq!((q_work,r_work),(1,257)); let q_clear=&mut *q_output; let q_cleared=clear_div_work(q_clear,q_work,cancel); match q_cleared {Ok(())=>(),Err(error)=>return Err(error)}
    let mut r_next=0; let mut r_step=&mut *r_output; let mut next_ref=&mut r_next; let mut stepped=clear_div_step(r_step,r_work,next_ref,cancel);
    let done=match stepped {Ok(done)=>done,Err(error)=>return Err(error)}; assert!(!done); assert_eq!(r_next,256); assert!(r_output[..256].iter().all(|&x|x==0)); assert_eq!(r_output[256],u32::MAX);
    state.request_cancel(); r_step=&mut *r_output; next_ref=&mut r_next; stepped=clear_div_step(r_step,r_work,next_ref,cancel);
    assert_eq!(r_next,256); assert!(r_output[..256].iter().all(|&x|x==0)); assert_eq!(r_output[256],u32::MAX);
    match stepped {Err(error)=>Err(error),Ok(_)=>panic!("清零取消不得续跑")}
}
