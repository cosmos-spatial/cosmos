//! finish阶段的真实受测段；断言和取消请求只在调用段之间。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,div_rem_capacity::check_div_outputs};
use super::super::split::split_outputs;
use crate::{div_rem_work::divide_work,div_rem_finish::finish_div_value};
/// 单owner完整D保持到实际释放，取消后立即结束，不消费或恢复半成品。
/// 内部段≤256字/对，整体初始化O(target)，控制额外O(1)，无共享可写状态/借用逃逸。
pub(super) fn run_finish(ledger:&ResourceLedger,u:&NaturalRef<'_>,d:&NaturalRef<'_>,q_capacity:&NaturalCapacity,r_capacity:&NaturalCapacity,layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<Ordering> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout); let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner; let mut loan=owner_ref.loan(); let layout_ref=&layout; let target=layout_ref.capacity();
    let fill_loan=&mut loan; let filled=fill_loan.fill_to(target,u32::MAX,cancel); match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_loan=&loan; let filled_len=read_loan.len(); let inconsistent=filled_len!=target; if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let write_loan=&mut loan; let output=write_loan.as_mut_slice(); let partition_output=&mut *output; let partitioned=split_outputs(partition_output,q_capacity,r_capacity);
    let parts=match partitioned {Ok(parts)=>parts,Err(error)=>return Err(error)}; let (q_output,r_output)=parts;
    let q_preflight=&*q_output; let r_preflight=&*r_output; let checked=check_div_outputs(u,d,q_preflight,r_preflight,q_capacity,r_capacity);
    let validated=match checked {Ok(validated)=>validated,Err(error)=>return Err(error)}; let (q_max,r_max,q_work,r_work)=validated;
    assert!(q_max>=1); assert!(r_max>=1);
    assert_eq!((q_work,r_work),(2,2)); let work_q=&mut *q_output; let work_option=Some(work_q); let work_r=&mut *r_output;
    let worked=divide_work(u,d,work_option,work_r,r_work,cancel); let counts=match worked {Ok(counts)=>counts,Err(error)=>return Err(error)}; let (q_used,r_used)=counts;
    let q_finish=&mut *q_output; let q_constructed=finish_div_value(q_finish,q_work,q_used,q_max,cancel); let q_value=match q_constructed {Ok(q_value)=>q_value,Err(error)=>return Err(error)};
    assert_eq!(q_value.limbs(),&[1]); state.request_cancel(); let r_finish=&mut *r_output; let r_constructed=finish_div_value(r_finish,r_work,r_used,r_max,cancel);
    assert_eq!(q_value.limbs(),&[1]); match r_constructed {Err(error)=>Err(error),Ok(_)=>panic!("第二结果取消不得交单独Q")}
}
