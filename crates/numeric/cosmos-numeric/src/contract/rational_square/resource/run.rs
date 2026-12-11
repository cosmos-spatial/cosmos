//! 单owner/Loan完整初始化、三分、分类及真实释放。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{RationalRef,NaturalCapacity,SquareClassification,classify_rational_square};
use super::split::split_square_scratch;
/// 完整D保持至返回前owner实际释放；先填满和核长，再借三片调用分类。
/// O(容量+分类)时间、O(1)控制；无清理分配或输出借用逃逸，所有Err立即保持。
pub(super) fn run_owned(ledger:&ResourceLedger,input:&RationalRef<'_,'_>,root_capacity:&NaturalCapacity,
    remainder_capacity:&NaturalCapacity,threshold_capacity:&NaturalCapacity,layout:BufferLayout<u32>,cancel:CancellationToken<'_>)->Result<SquareClassification> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout);
    let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner;let mut loan=owner_ref.loan();let layout_ref=&layout;let target=layout_ref.capacity();
    let fill_loan=&mut loan;let filled=fill_loan.fill_to(target,u32::MAX,cancel);match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_loan=&loan;let filled_len=read_loan.len();let inconsistent=filled_len!=target;
    if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let write_loan=&mut loan;let output=write_loan.as_mut_slice();
    let partition_output=&mut *output;let partitioned=split_square_scratch(partition_output,root_capacity,remainder_capacity,threshold_capacity);
    let parts=match partitioned {Ok(parts)=>parts,Err(error)=>return Err(error)};let (root,remainder,threshold)=parts;
    let root_work=&mut *root;let remainder_work=&mut *remainder;let threshold_work=&mut *threshold;
    let classified=classify_rational_square(input,root_work,remainder_work,threshold_work,root_capacity,remainder_capacity,threshold_capacity,cancel);
    classified
}
