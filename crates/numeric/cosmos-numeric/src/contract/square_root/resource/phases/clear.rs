//! clear阶段：真实状态推进后请求取消，断言/请求位于验证边界。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,sqrt_rem_capacity::check_sqrt_rem_outputs};
use super::super::split::split_sqrt_outputs;
use crate::div_rem_clear::clear_div_step;
/// 两owner完整D保持至真实归还；双Loan段只调用Loan和numeric。
/// 每步≤256字/对，Err立即退出不消费/续跑半成品；O(N²)位准备及O(1)额外控制，无共享写。
pub(super) fn run_clear(ledger:&ResourceLedger,n:&NaturalRef<'_>,s_capacity:&NaturalCapacity,r_capacity:&NaturalCapacity,c_capacity:&NaturalCapacity,output_layout:BufferLayout<u32>,scratch_layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<Ordering> {
    let output_allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,output_layout); let mut output_owner=match output_allocated {Ok(output_owner)=>output_owner,Err(error)=>return Err(error)};
    let output_owner_ref=&mut output_owner; let mut output_loan=output_owner_ref.loan(); let output_layout_ref=&output_layout; let output_target=output_layout_ref.capacity();
    let output_fill_loan=&mut output_loan; let output_filled=output_fill_loan.fill_to(output_target,u32::MAX,cancel); match output_filled {Ok(())=>(),Err(error)=>return Err(error)}
    let output_read_loan=&output_loan; let output_filled_len=output_read_loan.len(); let output_inconsistent=output_filled_len!=output_target; if output_inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let output_write_loan=&mut output_loan; let output=output_write_loan.as_mut_slice(); let partition_output=&mut *output; let partitioned=split_sqrt_outputs(partition_output,s_capacity,r_capacity);
    let parts=match partitioned {Ok(parts)=>parts,Err(error)=>return Err(error)}; let (root_output,remainder_output)=parts;
    let c_allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,scratch_layout); let mut c_owner=match c_allocated {Ok(c_owner)=>c_owner,Err(error)=>return Err(error)};
    let c_owner_ref=&mut c_owner; let mut c_loan=c_owner_ref.loan(); let c_layout_ref=&scratch_layout; let c_target=c_layout_ref.capacity();
    let c_fill_loan=&mut c_loan; let c_filled=c_fill_loan.fill_to(c_target,u32::MAX,cancel); match c_filled {Ok(())=>(),Err(error)=>return Err(error)}
    let c_read_loan=&c_loan; let c_filled_len=c_read_loan.len(); let c_inconsistent=c_filled_len!=c_target; if c_inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let c_write_loan=&mut c_loan; let threshold_output=c_write_loan.as_mut_slice();
    let s_view=&*root_output; let r_view=&*remainder_output; let c_view=&*threshold_output;
    let checked=check_sqrt_rem_outputs(n,s_view,r_view,c_view,s_capacity,r_capacity,c_capacity); let validated=match checked {Ok(validated)=>validated,Err(error)=>return Err(error)};
    let s_work=validated.2; let r_work=validated.3; let c_work=validated.4;
    let mut next=0; let mut step_output=&mut *root_output; let mut next_ref=&mut next; let mut stepped=clear_div_step(step_output,s_work,next_ref,cancel); let done=match stepped {Ok(done)=>done,Err(error)=>return Err(error)};
    assert!(!done); assert_eq!((s_work,r_work,c_work,next),(257,257,257,256)); assert!(root_output[..256].iter().all(|&w|w==0)); assert_eq!(root_output[256],u32::MAX);
    state.request_cancel(); step_output=&mut *root_output; next_ref=&mut next; stepped=clear_div_step(step_output,s_work,next_ref,cancel);
    assert_eq!(next,256); assert_eq!(root_output[256],u32::MAX); assert!(remainder_output.iter().all(|&w|w==u32::MAX)); assert!(threshold_output.iter().all(|&w|w==u32::MAX));
    match stepped {Err(error)=>Err(error),Ok(_)=>panic!("根清零第二段取消不得完成")}
}
