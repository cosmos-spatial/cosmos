//! 行内及待行尾的真实分段取消，不偷交第257工作单位。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,mul_capacity::check_mul_output,mul_clear::clear_mul_step,mul_step::mul_step};

/// 固定MAX×256/257个MAX；先真实清零，首段row0/column256/carry=β−2。
/// 取消后进度和零尾保持，不完成/比较半成品；阶段调用之间才请求同state。
/// 全部跨段槽对应H_phase_step，完整owner归还后退账；O(target)存储/O(1)控制。
pub(super) fn run_step(ledger:&ResourceLedger,left:&NaturalRef<'_>,right:&NaturalRef<'_>,capacity:&NaturalCapacity,layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<Ordering> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout);
    let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner; let mut loan=owner_ref.loan(); let target=capacity.limb_capacity();
    let fill_loan=&mut loan; let filled=fill_loan.fill_to(target,u32::MAX,cancel);
    match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_loan=&loan; let filled_len=read_loan.len(); let inconsistent=filled_len!=target;
    if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let write_loan=&mut loan; let output=write_loan.as_mut_slice();
    let preflight_view=&*output; let checked=check_mul_output(left,right,preflight_view,capacity);
    let validated=match checked {Ok(validated)=>validated,Err(error)=>return Err(error)};
    let (max_bits,base_len,work_len)=validated; let mut clear_next=0_usize;
    loop {
        let clear_output=&mut *output; let clear_next_ref=&mut clear_next;
        let cleared=clear_mul_step(clear_output,work_len,clear_next_ref,cancel);
        let clear_finished=match cleared {Ok(clear_finished)=>clear_finished,Err(error)=>return Err(error)};
        if clear_finished {break;}
    }
    let left_limbs=left.limbs(); let right_limbs=right.limbs(); let n=left_limbs.len();
    let mut row=0_usize; let mut column=0_usize; let mut carry=0_u64;
    assert_eq!(n,1); assert!(max_bits==8224||max_bits==8256); assert!(base_len==256||base_len==257);
    let mut step_output=&mut *output; let mut row_ref=&mut row; let mut column_ref=&mut column; let mut carry_ref=&mut carry;
    let mut stepped=mul_step(left_limbs,right_limbs,step_output,work_len,row_ref,column_ref,carry_ref,cancel);
    let step_finished=match stepped {Ok(step_finished)=>step_finished,Err(error)=>return Err(error)};
    assert!(!step_finished); assert_eq!(row,0); assert_eq!(column,256); assert_eq!(carry,0xffff_fffe);
    assert_eq!(output[0],1); assert!(output[1..256].iter().all(|&x|x==u32::MAX));
    assert!(output[256..].iter().all(|&x|x==0));
    state.request_cancel(); step_output=&mut *output; row_ref=&mut row; column_ref=&mut column; carry_ref=&mut carry;
    stepped=mul_step(left_limbs,right_limbs,step_output,work_len,row_ref,column_ref,carry_ref,cancel);
    assert_eq!(row,0); assert_eq!(column,256); assert_eq!(carry,0xffff_fffe);
    assert_eq!(output[0],1); assert!(output[1..256].iter().all(|&x|x==u32::MAX)); assert!(output[256..].iter().all(|&x|x==0));
    match stepped {Err(error)=>Err(error),Ok(_)=>panic!("行内/待行尾取消不得形成数学值")}
}
