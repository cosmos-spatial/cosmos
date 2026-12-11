//! fill阶段：真实状态推进后请求取消，断言/请求位于验证边界。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity};
use super::super::split::split_sqrt_outputs;
/// 两owner完整D保持至真实归还；双Loan段只调用Loan和numeric。
/// 每步≤256字/对，Err立即退出不消费/续跑半成品；O(N²)位准备及O(1)额外控制，无共享写。
pub(super) fn run_fill(ledger:&ResourceLedger,_n:&NaturalRef<'_>,s_capacity:&NaturalCapacity,r_capacity:&NaturalCapacity,_c_capacity:&NaturalCapacity,output_layout:BufferLayout<u32>,scratch_layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<Ordering> {
    let output_allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,output_layout); let mut output_owner=match output_allocated {Ok(output_owner)=>output_owner,Err(error)=>return Err(error)};
    let output_owner_ref=&mut output_owner; let mut output_loan=output_owner_ref.loan(); let output_layout_ref=&output_layout; let output_target=output_layout_ref.capacity();
    let output_fill_loan=&mut output_loan; let output_filled=output_fill_loan.fill_to(output_target,u32::MAX,cancel); match output_filled {Ok(())=>(),Err(error)=>return Err(error)}
    let output_read_loan=&output_loan; let output_filled_len=output_read_loan.len(); let output_inconsistent=output_filled_len!=output_target; if output_inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let output_write_loan=&mut output_loan; let output=output_write_loan.as_mut_slice(); let partition_output=&mut *output; let partitioned=split_sqrt_outputs(partition_output,s_capacity,r_capacity);
    let parts=match partitioned {Ok(parts)=>parts,Err(error)=>return Err(error)}; let (root_output,remainder_output)=parts;
    assert_eq!(root_output.len(),257); assert_eq!(remainder_output.len(),257);
    let c_allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,scratch_layout); let mut c_owner=match c_allocated {Ok(c_owner)=>c_owner,Err(error)=>return Err(error)};
    let c_owner_ref=&mut c_owner; let mut c_loan=c_owner_ref.loan(); let c_layout_ref=&scratch_layout; let c_target=c_layout_ref.capacity(); let partial_target=256;
    let c_fill_loan=&mut c_loan; let mut c_filled=c_fill_loan.fill_to(partial_target,u32::MAX,cancel); match c_filled {Ok(())=>(),Err(error)=>return Err(error)}
    let c_read_loan=&c_loan; let mut initialized=c_read_loan.len(); let inconsistent=initialized!=partial_target; if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    assert_eq!(c_target,257); state.request_cancel(); let c_fill_again=&mut c_loan; c_filled=c_fill_again.fill_to(c_target,u32::MAX,cancel);
    let c_read_again=&c_loan; initialized=c_read_again.len(); assert_eq!(initialized,256);
    match c_filled {Err(error)=>Err(error),Ok(())=>panic!("C初始化取消不得完成")}
}
