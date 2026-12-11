//! 已完成主体后请求取消；允许末字写入，严格工厂仍不得交付值。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result,checked::checked_u64_to_usize};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,shl_capacity::check_shl_output,shl_step::shl_step,shl_finish::finish_shl};

/// 槽为H_phase_step加finish_output/完整completed；固定驱动[MAX]<<31。
/// 主体next1/carry0x7fffffff/used1后请求取消，真实finish可写末carry，
/// 工厂Cancelled则只转错误；意外Ok(_)也不命名或消费NaturalRef。
/// 请求/断言在被测调用段外；owner/Loan全结束后真实释放再退账，无逃逸。
pub(super) fn run_finish(ledger:&ResourceLedger,value:&NaturalRef<'_>,shift:u64,capacity:&NaturalCapacity,layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<Ordering> {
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
    let step_output=&mut *output;
    let next_ref=&mut next;
    let carry_ref=&mut carry;
    let used_ref=&mut used;
    let stepped=shl_step(input,step_output,whole,residual,body_end,next_ref,carry_ref,used_ref,cancel);
    let finished=match stepped {Ok(finished)=>finished,Err(error)=>return Err(error)};
    assert!(finished);assert_eq!(next,1);assert_eq!(carry,0x7fff_ffff);assert_eq!(used,1);assert_eq!(output[0],0x8000_0000);
    state.request_cancel();
    let finish_output=output;
    let completed=finish_shl(finish_output,body_end,residual,carry,used,max_bits,cancel);
    match completed {Err(error)=>Err(error),Ok(_)=>panic!("完成取消后不得消费数值")}
}
