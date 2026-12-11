//! threshold阶段：真实状态推进后请求取消，断言/请求位于验证边界。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,sqrt_rem_capacity::check_sqrt_rem_outputs};
use super::super::split::split_sqrt_outputs;
use crate::{sqrt_rem_work::sqrt_rem_work,sqrt_rem_threshold::make_sqrt_threshold_step};
/// 两owner完整D保持至真实归还；双Loan段只调用Loan和numeric。
/// 每步≤256字/对，Err立即退出不消费/续跑半成品；O(N²)位准备及O(1)额外控制，无共享写。
pub(super) fn run_threshold(ledger:&ResourceLedger,n:&NaturalRef<'_>,seed:&NaturalRef<'_>,s_capacity:&NaturalCapacity,r_capacity:&NaturalCapacity,c_capacity:&NaturalCapacity,output_layout:BufferLayout<u32>,scratch_layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<Ordering> {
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
    let seed_s_view=&*root_output; let seed_r_view=&*remainder_output; let seed_c_view=&*threshold_output;
    let seed_checked=check_sqrt_rem_outputs(seed,seed_s_view,seed_r_view,seed_c_view,s_capacity,r_capacity,c_capacity); let seed_validated=match seed_checked {Ok(seed_validated)=>seed_validated,Err(error)=>return Err(error)};
    let seed_s_work=seed_validated.2; let seed_r_work=seed_validated.3; let seed_c_work=seed_validated.4;
    let different=seed_s_work!=s_work||seed_r_work!=r_work||seed_c_work!=c_work; if different {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let seed_root=&mut *root_output; let seed_remainder=&mut *remainder_output; let seed_threshold=&mut *threshold_output;
    let seeded=sqrt_rem_work(seed,seed_root,seed_remainder,seed_threshold,seed_s_work,seed_r_work,seed_c_work,cancel); let counts=match seeded {Ok(counts)=>counts,Err(error)=>return Err(error)}; let (s_used,r_used)=counts;
    assert_eq!((s_work,r_work,c_work),(257,257,257)); assert!(s_used>0); assert!(r_used<=r_work);
    let root_view=&*root_output; let root_range=..s_used; let root_found=root_view.get(root_range); let root_prefix=match root_found {Some(root_prefix)=>root_prefix,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
    let mut threshold_next=0; let mut threshold_carry=1; let mut threshold_used=0;
    let mut threshold_work=&mut *threshold_output; let mut threshold_next_ref=&mut threshold_next; let mut threshold_carry_ref=&mut threshold_carry; let mut threshold_used_ref=&mut threshold_used;
    let mut threshold_stepped=make_sqrt_threshold_step(root_prefix,threshold_work,c_work,threshold_next_ref,threshold_carry_ref,threshold_used_ref,cancel); let threshold_done=match threshold_stepped {Ok(threshold_done)=>threshold_done,Err(error)=>return Err(error)};
    assert!(!threshold_done); assert_eq!((threshold_next,threshold_carry,threshold_used),(256,3,256)); assert_eq!(threshold_output[0],u32::MAX-2); assert!(threshold_output[1..256].iter().all(|&w|w==u32::MAX)); assert_eq!(threshold_output[256],3);
    state.request_cancel(); threshold_work=&mut *threshold_output; threshold_next_ref=&mut threshold_next; threshold_carry_ref=&mut threshold_carry; threshold_used_ref=&mut threshold_used;
    threshold_stepped=make_sqrt_threshold_step(root_prefix,threshold_work,c_work,threshold_next_ref,threshold_carry_ref,threshold_used_ref,cancel);
    assert_eq!((threshold_next,threshold_carry,threshold_used),(256,3,256)); assert_eq!(threshold_output[256],3);
    match threshold_stepped {Err(error)=>Err(error),Ok(_)=>panic!("阈值第二段取消不得完成")}
}
