//! 全部数学内容和行尾完成后，唯一严格工厂仍观察取消。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,mul_capacity::check_mul_output,mul_clear::clear_mul_step,mul_step::mul_step,mul_finish::finish_mul};

/// 固定MAX²；全部真实段完成，再请求同state取消。finish只转Err，意外Ok也
/// 不命名或消费NaturalRef。H_phase_step另加五个完成布尔量及最终M/R(N)。
/// 无借用逃逸；完整owner实际归还后才退账，清理不分配，额外控制O(1)。
pub(super) fn run_finish(ledger:&ResourceLedger,left:&NaturalRef<'_>,right:&NaturalRef<'_>,capacity:&NaturalCapacity,layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<Ordering> {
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
    loop {
        let step_output=&mut *output; let row_ref=&mut row; let column_ref=&mut column; let carry_ref=&mut carry;
        let stepped=mul_step(left_limbs,right_limbs,step_output,work_len,row_ref,column_ref,carry_ref,cancel);
        let step_finished=match stepped {Ok(step_finished)=>step_finished,Err(error)=>return Err(error)};
        if step_finished {break;}
    }
    let clear_done=clear_next==work_len; let rows_done=row==n; let column_done=column==0; let carry_done=carry==0;
    let complete=clear_done&&rows_done&&column_done&&carry_done;
    if !complete {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    assert_eq!(row,1); assert_eq!(column,0); assert_eq!(carry,0); assert_eq!(&output[..],&[1,0xffff_fffe]);
    state.request_cancel(); let finish_output=output;
    let completed=finish_mul(finish_output,base_len,work_len,max_bits,cancel);
    match completed {Err(error)=>Err(error),Ok(_)=>panic!("工厂取消不得消费NaturalRef")}
}
