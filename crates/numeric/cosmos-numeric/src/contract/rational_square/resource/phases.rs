//! 两个必要内部取消接缝；不修改公开生产接口或增加回调。
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{RationalRef,NaturalCapacity,SquareClassification,IntegerSign,common::observe,
    rational_square_capacity::check_rational_square_scratch,rational_square::classify_natural_square};
use super::split::split_square_scratch;
/// 完整258字owner持续计D，先填256，再真实请求取消，续填必须得到真实Err。
/// 未完成整块初始化不取得工作片；意外成功空上下文IIV，无伪造取消。
/// O(容量)时间/O(1)控制，无清理分配或借用逃逸。
pub(super) fn run_fill_cancel(ledger:&ResourceLedger,layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<SquareClassification> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout);
    let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner;let mut loan=owner_ref.loan();let layout_ref=&layout;let target=layout_ref.capacity();
    let prefix=256;let target_short=target<=prefix;if target_short {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let fill_loan=&mut loan;let first_fill=fill_loan.fill_to(prefix,u32::MAX,cancel);match first_fill {Ok(())=>(),Err(error)=>return Err(error)}
    let read_loan=&loan;let filled_len=read_loan.len();let inconsistent=filled_len!=prefix;
    if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    state.request_cancel();let finish_loan=&mut loan;let second_fill=finish_loan.fill_to(target,u32::MAX,cancel);
    match second_fill {Err(error)=>Err(error),Ok(())=>Err(Error::new(ErrorCode::InternalInvariantViolation))}
}
/// 第一自然助手实际Square且借用结束后取消，第二助手真Err原传，意外Ok立即IIV。
/// 该接缝不能被finish成功末取消掩盖，不声称注入同一公开调用机器栈。
/// 完整初始化及预检后才计算，O(容量+分类)时间/O(1)控制，无清理分配或借用逃逸。
pub(super) fn run_between_cancel(ledger:&ResourceLedger,input:&RationalRef<'_,'_>,root_capacity:&NaturalCapacity,
    remainder_capacity:&NaturalCapacity,threshold_capacity:&NaturalCapacity,layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<SquareClassification> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout);
    let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner;let mut loan=owner_ref.loan();let layout_ref=&layout;let target=layout_ref.capacity();
    let fill_loan=&mut loan;let filled=fill_loan.fill_to(target,u32::MAX,cancel);match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_loan=&loan;let filled_len=read_loan.len();let inconsistent=filled_len!=target;
    if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let write_loan=&mut loan;let output=write_loan.as_mut_slice();
    let partition_output=&mut *output;let partitioned=split_square_scratch(partition_output,root_capacity,remainder_capacity,threshold_capacity);
    let parts=match partitioned {Ok(parts)=>parts,Err(error)=>return Err(error)};let (root,remainder,threshold)=parts;
    let observed=observe(cancel);match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let root_preflight=&*root;let remainder_preflight=&*remainder;let threshold_preflight=&*threshold;
    let checked=check_rational_square_scratch(input,root_preflight,remainder_preflight,threshold_preflight,root_capacity,remainder_capacity,threshold_capacity);
    match checked {Ok(())=>(),Err(error)=>return Err(error)}
    let numerator=input.numerator();let sign=numerator.sign();
    match sign {IntegerSign::Positive=>(),IntegerSign::Negative|IntegerSign::Zero=>return Err(Error::new(ErrorCode::InternalInvariantViolation))}
    let magnitude=numerator.magnitude();let denominator=input.denominator();
    let first_root=&mut *root;let first_remainder=&mut *remainder;let first_threshold=&mut *threshold;
    let first=classify_natural_square(magnitude,first_root,first_remainder,first_threshold,root_capacity,remainder_capacity,threshold_capacity,cancel);
    let first_class=match first {Ok(classified)=>classified,Err(error)=>return Err(error)};
    match first_class {SquareClassification::Square=>(),SquareClassification::NonSquare=>return Err(Error::new(ErrorCode::InternalInvariantViolation))}
    state.request_cancel();
    let second_root=&mut *root;let second_remainder=&mut *remainder;let second_threshold=&mut *threshold;
    let second=classify_natural_square(denominator,second_root,second_remainder,second_threshold,root_capacity,remainder_capacity,threshold_capacity,cancel);
    match second {Err(error)=>Err(error),Ok(_)=>Err(Error::new(ErrorCode::InternalInvariantViolation))}
}
