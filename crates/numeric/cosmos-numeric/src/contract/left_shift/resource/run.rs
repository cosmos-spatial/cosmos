//! 唯一真实输出owner，完整初始化后只消费成功左移。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,shl_natural,compare_natural};

/// layout/capacity同源；输入及expected规范只读，output独占且完整初始化。
/// 左移Err立即退出，不将半成品重新规范或比较；Ok仅比较后返回标量。
/// 数学短前缀不truncate，整个D直到owner实际归还存储才退账。所有出口
/// 结束视图/Loan后析构owner，回到Open/U=E/P0，外层才seal，无提前退账。
/// 容量m时O(m)时间/真实空间、控制O(1)；清理不申请或取消，无借用逃逸。
pub(super) fn run_owned(ledger:&ResourceLedger,value:&NaturalRef<'_>,shift:u64,expected:&NaturalRef<'_>,capacity:&NaturalCapacity,layout:BufferLayout<u32>,cancel:CancellationToken<'_>)->Result<Ordering> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout);
    let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner;
    let mut loan=owner_ref.loan();
    let target=capacity.limb_capacity();
    let fill_loan=&mut loan;
    let filled=fill_loan.fill_to(target,0,cancel);
    match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_loan=&loan;
    let filled_len=read_loan.len();
    let inconsistent=filled_len!=target;
    if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let write_loan=&mut loan;
    let output=write_loan.as_mut_slice();
    let shifted=shl_natural(value,shift,output,capacity,cancel);
    let shifted_value=match shifted {Ok(shifted_value)=>shifted_value,Err(error)=>return Err(error)};
    let shifted_ref=&shifted_value;
    let compared=compare_natural(shifted_ref,expected,cancel);
    compared
}
