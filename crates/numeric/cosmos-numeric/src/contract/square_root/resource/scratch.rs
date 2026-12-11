//! C独立owner作用域；共同结果只借外层S/R，C实际归还后才返回外层。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,sqrt_rem_natural};
/// 申请C时仅输出Loan活跃；双Loan段仅Loan/numeric，不调用Runtime设施。
/// C完整MAX初始化，C派生借用/Loan先结束，owner实际归还后才退账；Err不交半结果。
/// N位参考O(N²)位工作，完整工作存储O(N)，额外控制O(1)，无共享写或清理分配。
pub(super) fn calculate_with_scratch<'s,'r>(ledger:&ResourceLedger,n:&NaturalRef<'_>,root:&'s mut[u32],remainder:&'r mut[u32],s_capacity:&NaturalCapacity,r_capacity:&NaturalCapacity,c_capacity:&NaturalCapacity,scratch_layout:BufferLayout<u32>,cancel:CancellationToken<'_>)->Result<(NaturalRef<'s>,NaturalRef<'r>)> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,scratch_layout); let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner; let mut loan=owner_ref.loan(); let layout_ref=&scratch_layout; let target=layout_ref.capacity();
    let fill_loan=&mut loan; let filled=fill_loan.fill_to(target,u32::MAX,cancel); match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_loan=&loan; let filled_len=read_loan.len(); let inconsistent=filled_len!=target; if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let write_loan=&mut loan; let output=write_loan.as_mut_slice();
    let work_root=&mut *root; let work_remainder=&mut *remainder; let work_threshold=&mut *output;
    let calculated=sqrt_rem_natural(n,work_root,work_remainder,work_threshold,s_capacity,r_capacity,c_capacity,cancel); calculated
}
