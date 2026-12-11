//! 真实零前缀/源区首段后请求取消，第二步不得推进或完成结果。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result,checked::checked_u64_to_usize};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,shl_capacity::check_shl_output,shl_step::shl_step};

/// 精确P_step/H_phase_step槽；固定驱动为257零前缀或257源字，两者同位界。
/// 生产同源预检/分解后调用真实step；断言/请求在被测调用段外。第二步
/// Cancelled保持next/carry/used和未写尾部，Err不完成或compare半成品。
/// 完整D在owner真实释放前持续计量，无Loan逃逸；控制O(1)，申请O(target)。
pub(super) fn run_step(ledger:&ResourceLedger,value:&NaturalRef<'_>,shift:u64,capacity:&NaturalCapacity,layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<Ordering> {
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
    let preflight_view=&*output;
    let checked=check_shl_output(value,shift,preflight_view,capacity);
    let max_bits=match checked {Ok(max_bits)=>max_bits,Err(error)=>return Err(error)};
    let input=value.limbs();
    let n=input.len();
    let whole64=shift/32;
    let residual64=shift%32;
    let bad_residual=residual64>=32;
    if bad_residual {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let residual=residual64 as u32;
    let converted=checked_u64_to_usize(whole64);
    let whole=match converted {Some(whole)=>whole,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let actual=output.len();
    let bad_whole=whole>actual;
    if bad_whole {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=actual-whole;
    let bad_source=n>remaining;
    if bad_source {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let body_end=whole+n;
    let mut next=0_usize;
    let mut carry=0_u64;
    let mut used=0_usize;
    let mut step_output=&mut *output;
    let mut next_ref=&mut next;
    let mut carry_ref=&mut carry;
    let mut used_ref=&mut used;
    let mut stepped=shl_step(input,step_output,whole,residual,body_end,next_ref,carry_ref,used_ref,cancel);
    let finished=match stepped {Ok(finished)=>finished,Err(error)=>return Err(error)};
    assert!(!finished);assert_eq!(next,256);assert_eq!(max_bits,8225);
    if whole==257 {assert_eq!(carry,0);assert_eq!(used,0);assert!(output[..256].iter().all(|&x|x==0));}
    else {assert_eq!(whole,0);assert_eq!(carry,1);assert_eq!(used,256);assert_eq!(output[0],0xffff_fffe);assert!(output[1..256].iter().all(|&x|x==u32::MAX));}
    assert_eq!(&output[256..],&[0,0]);
    state.request_cancel();
    step_output=&mut *output;next_ref=&mut next;carry_ref=&mut carry;used_ref=&mut used;
    stepped=shl_step(input,step_output,whole,residual,body_end,next_ref,carry_ref,used_ref,cancel);
    assert_eq!(next,256);assert_eq!(&output[256..],&[0,0]);
    if whole==257 {assert_eq!(carry,0);assert_eq!(used,0);}else {assert_eq!(carry,1);assert_eq!(used,256);}
    match stepped {Err(error)=>Err(error),Ok(_)=>panic!("取消半成品不得形成或比较数值")}
}
