//! 唯一真实输出owner；以MAX完整初始化后只消费成功的精确乘法。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,mul_natural,compare_natural};
/// capacity/layout同源；输入/expected规范且不交，输出独占完整初始化。
/// Err立即退出不重包装半成品。结果和Loan结束后owner先实际释放存储再退账，
/// 不按used/初始化进度提前减少D；外层才seal。O(nm+n+m+target)时间、
/// O(target)真实存储/额外O(1)控制，无借用逃逸或清理分配。
pub(super) fn run_owned(ledger:&ResourceLedger,left:&NaturalRef<'_>,right:&NaturalRef<'_>,expected:&NaturalRef<'_>,capacity:&NaturalCapacity,layout:BufferLayout<u32>,cancel:CancellationToken<'_>)->Result<Ordering> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout);
    let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner; let mut loan=owner_ref.loan(); let target=capacity.limb_capacity();
    let fill_loan=&mut loan; let filled=fill_loan.fill_to(target,u32::MAX,cancel);
    match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_loan=&loan; let filled_len=read_loan.len(); let inconsistent=filled_len!=target;
    if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let write_loan=&mut loan; let output=write_loan.as_mut_slice();
    let multiplied=mul_natural(left,right,output,capacity,cancel);
    let product=match multiplied {Ok(product)=>product,Err(error)=>return Err(error)};
    let product_ref=&product; let compared=compare_natural(product_ref,expected,cancel); compared
}
