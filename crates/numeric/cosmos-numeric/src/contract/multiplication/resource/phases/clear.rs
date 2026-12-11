//! dirty清零首段后取消；Loan完整初始化不等于数学清零。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{NaturalRef,NaturalCapacity,mul_capacity::check_mul_output,mul_clear::clear_mul_step};

/// 固定MAX×257个MAX，work258；首段只清256字，取消后余2字及进度保持。
/// 断言/请求在真实段间，无回调；不进乘法/工厂，不交数学值。
/// 真实O(target)存储直到owner归还才退账，控制O(1)，无清理分配。
pub(super) fn run_clear(ledger:&ResourceLedger,left:&NaturalRef<'_>,right:&NaturalRef<'_>,capacity:&NaturalCapacity,layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<Ordering> {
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
    assert_eq!(base_len,257); assert_eq!(work_len,258); assert_eq!(max_bits,8256);
    let mut clear_output=&mut *output; let mut clear_next_ref=&mut clear_next;
    let mut cleared=clear_mul_step(clear_output,work_len,clear_next_ref,cancel);
    let clear_finished=match cleared {Ok(clear_finished)=>clear_finished,Err(error)=>return Err(error)};
    assert!(!clear_finished); assert_eq!(clear_next,256);
    assert!(output[..256].iter().all(|&x|x==0)); assert_eq!(&output[256..],&[u32::MAX,u32::MAX]);
    state.request_cancel(); clear_output=&mut *output; clear_next_ref=&mut clear_next;
    cleared=clear_mul_step(clear_output,work_len,clear_next_ref,cancel);
    assert_eq!(clear_next,256); assert!(output[..256].iter().all(|&x|x==0));
    assert_eq!(&output[256..],&[u32::MAX,u32::MAX]);
    match cleared {Err(error)=>Err(error),Ok(_)=>panic!("清零取消不得进入乘法或工厂")}
}
