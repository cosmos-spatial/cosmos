//! 一个完整 owner/Loan 初始化、受检二分和真实有理比较；返回前真实归还。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{RationalRef,NaturalCapacity,compare_rational};
use super::split::split_outputs;
/// P/Q共同占同一owner，完整D从实际取得至实际释放保持，所有Err立即退出。
/// 两输入为预先真实规范值；完整MAX初始化并核长度后才借互斥产品片。
/// 时间为初始化及比较之和，控制O(1)，存储按layout完整容量；无清理分配或借用逃逸。
pub(super) fn run_owned(
    ledger:&ResourceLedger,left:&RationalRef<'_,'_>,right:&RationalRef<'_,'_>,
    q_capacity:&NaturalCapacity,r_capacity:&NaturalCapacity,layout:BufferLayout<u32>,cancel:CancellationToken<'_>,
)->Result<Ordering> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout);
    let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner;let mut loan=owner_ref.loan();let layout_ref=&layout;
    let target=layout_ref.capacity();let fill_loan=&mut loan;
    let filled=fill_loan.fill_to(target,u32::MAX,cancel);
    match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_loan=&loan;let filled_len=read_loan.len();let inconsistent=filled_len!=target;
    if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let write_loan=&mut loan;let output=write_loan.as_mut_slice();
    let partition_output=&mut *output;let partitioned=split_outputs(partition_output,q_capacity,r_capacity);
    let parts=match partitioned {Ok(parts)=>parts,Err(error)=>return Err(error)};
    let (left_output,right_output)=parts;
    let left_work=&mut *left_output;let right_work=&mut *right_output;
    let compared=compare_rational(left,right,left_work,right_work,q_capacity,r_capacity,cancel);
    compared
}
