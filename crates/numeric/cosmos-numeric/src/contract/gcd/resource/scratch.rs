//! scratch单独的真实owner作用域；返回类型只借外层G。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,gcd_natural};
use super::split::split_scratch;
/// scratch完整MAX初始化后受检三分；Err立即退出，完整D持续至真实释放。
/// 返回不携scratch寿命，释放后才回外层；无清理分配/unsafe/共享写。
/// 时间O(K³+target)、存储O(target)，额外控制O(1)，长段每≤256字观察取消。
pub(super) fn run_scratch<'g>(ledger:&ResourceLedger,left:&NaturalRef<'_>,right:&NaturalRef<'_>,g_output:&'g mut[u32],g_capacity:&NaturalCapacity,scratch_capacity:&NaturalCapacity,scratch_layout:BufferLayout<u32>,cancel:CancellationToken<'_>)->Result<NaturalRef<'g>> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,scratch_layout); let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner; let mut loan=owner_ref.loan(); let layout_ref=&scratch_layout; let target=layout_ref.capacity();
    let fill_loan=&mut loan; let filled=fill_loan.fill_to(target,u32::MAX,cancel); match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_loan=&loan; let filled_len=read_loan.len(); let inconsistent=filled_len!=target; if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let write_loan=&mut loan; let output=write_loan.as_mut_slice(); let partition_view=&mut *output; let partitioned=split_scratch(partition_view,scratch_capacity);
    let parts=match partitioned {Ok(parts)=>parts,Err(error)=>return Err(error)}; let (x_output,y_output,r_output)=parts;
    let work_x=&mut *x_output; let work_y=&mut *y_output; let work_r=&mut *r_output;
    let computed=gcd_natural(left,right,g_output,work_x,work_y,work_r,g_capacity,scratch_capacity,cancel); computed
}
