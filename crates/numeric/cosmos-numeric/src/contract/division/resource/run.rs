//! 单owner完整MAX初始化、双输出计算及分别比较；归还后才由外层seal。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,div_rem_natural,compare_natural};
use super::split::split_outputs;
/// 规划/布局同源，四规范片真实不交；完整取得的owner持续计D，任何Err立即退出。
/// Q/R都成功才分别比较；所有视图/片/Loan结束后owner真实释放再退账。
/// 时间O(U·R_work+target)，额外控制O(1)，实际存储O(target)，无借用逃逸/清理分配。
pub(super) fn run_owned(ledger:&ResourceLedger,u:&NaturalRef<'_>,d:&NaturalRef<'_>,expected_q:&NaturalRef<'_>,expected_r:&NaturalRef<'_>,q_capacity:&NaturalCapacity,r_capacity:&NaturalCapacity,layout:BufferLayout<u32>,cancel:CancellationToken<'_>)->Result<Ordering> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout); let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner; let mut loan=owner_ref.loan(); let layout_ref=&layout; let target=layout_ref.capacity();
    let fill_loan=&mut loan; let filled=fill_loan.fill_to(target,u32::MAX,cancel); match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_loan=&loan; let filled_len=read_loan.len(); let inconsistent=filled_len!=target; if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let write_loan=&mut loan; let output=write_loan.as_mut_slice(); let partition_output=&mut *output; let partitioned=split_outputs(partition_output,q_capacity,r_capacity);
    let parts=match partitioned {Ok(parts)=>parts,Err(error)=>return Err(error)}; let (q_output,r_output)=parts;
    let work_q=&mut *q_output; let work_r=&mut *r_output; let divided=div_rem_natural(u,d,work_q,work_r,q_capacity,r_capacity,cancel);
    let values=match divided {Ok(values)=>values,Err(error)=>return Err(error)}; let (q_value,r_value)=values; let q_ref=&q_value; let r_ref=&r_value;
    let q_compared=compare_natural(q_ref,expected_q,cancel); let q_order=match q_compared {Ok(q_order)=>q_order,Err(error)=>return Err(error)};
    let r_compared=compare_natural(r_ref,expected_r,cancel); let r_order=match r_compared {Ok(r_order)=>r_order,Err(error)=>return Err(error)};
    let chosen=match q_order {Ordering::Equal=>r_order,Ordering::Less=>Ordering::Less,Ordering::Greater=>Ordering::Greater}; Ok(chosen)
}
