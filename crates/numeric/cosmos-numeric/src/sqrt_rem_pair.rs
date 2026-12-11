//! 一轮二位递推：旧S先构C，完成T比较/减法后才更新根，保持共同数学关系。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use crate::{common::observe,sqrt_rem_threshold::make_sqrt_threshold_step,sqrt_rem_shift::shift_sqrt_remainder_step,div_rem_compare::compare_div_remainder,div_rem_sub::sub_div_remainder_step,div_rem_shift::shift_div_remainder_step};
/// 前件为已完成前缀P=S²+R、R≤2S、真实used和三完整工作域；digit≤3。
/// 成功得到4P+digit=S'²+R'及R'≤2S'；三段算术末进/借位均核0。
/// 每阶段仅入口清used，跨256段保持；规范共享prefix用毕后才可变重借。
/// 任一错误立即退出，部分S/R不交付或续跑。O(S工作字+R工作字+C工作字)时间、
/// O(1)额外空间；全部可写片互斥且不交活输入，无申请、共享写或借用逃逸。
pub(crate) fn advance_sqrt_pair(root:&mut[u32],remainder:&mut[u32],threshold:&mut[u32],root_work:usize,remainder_work:usize,threshold_work:usize,digit:u64,root_used:&mut usize,remainder_used:&mut usize,cancel:CancellationToken<'_>)->Result<()> {
    let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let bad_digit=digit>3; if bad_digit {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let bad_root_used=*root_used>root_work; if bad_root_used {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let root_view=&*root; let root_range=..*root_used; let root_found=root_view.get(root_range); let root_prefix=match root_found {Some(root_prefix)=>root_prefix,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
    let mut threshold_next=0; let mut threshold_carry=1; let mut threshold_used=0;
    loop {let threshold_output=&mut *threshold; let threshold_next_ref=&mut threshold_next; let threshold_carry_ref=&mut threshold_carry; let threshold_used_ref=&mut threshold_used;
        let threshold_stepped=make_sqrt_threshold_step(root_prefix,threshold_output,threshold_work,threshold_next_ref,threshold_carry_ref,threshold_used_ref,cancel); let threshold_done=match threshold_stepped {Ok(threshold_done)=>threshold_done,Err(error)=>return Err(error)}; if threshold_done {break;}
    }
    let bad_threshold_carry=threshold_carry!=0; if bad_threshold_carry {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    *remainder_used=0; let mut shift_next=0; let mut shift_carry=digit;
    loop {let shift_output=&mut *remainder; let shift_next_ref=&mut shift_next; let shift_carry_ref=&mut shift_carry; let shift_used_ref=&mut *remainder_used;
        let shifted=shift_sqrt_remainder_step(shift_output,remainder_work,shift_next_ref,shift_carry_ref,shift_used_ref,cancel); let shift_done=match shifted {Ok(shift_done)=>shift_done,Err(error)=>return Err(error)}; if shift_done {break;}
    }
    let bad_shift_carry=shift_carry!=0; if bad_shift_carry {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let threshold_view=&*threshold; let threshold_range=..threshold_used; let threshold_found=threshold_view.get(threshold_range); let threshold_prefix=match threshold_found {Some(threshold_prefix)=>threshold_prefix,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
    let remainder_view=&*remainder; let compared=compare_div_remainder(remainder_view,*remainder_used,threshold_prefix,cancel); let order=match compared {Ok(order)=>order,Err(error)=>return Err(error)};
    let subtract=match order {Ordering::Less=>false,Ordering::Equal=>true,Ordering::Greater=>true};
    if subtract {
        *remainder_used=0; let mut sub_next=0; let mut sub_borrow=0;
        loop {let sub_output=&mut *remainder; let sub_next_ref=&mut sub_next; let sub_borrow_ref=&mut sub_borrow; let sub_used_ref=&mut *remainder_used;
            let subtracted=sub_div_remainder_step(threshold_prefix,sub_output,remainder_work,sub_next_ref,sub_borrow_ref,sub_used_ref,cancel); let sub_done=match subtracted {Ok(sub_done)=>sub_done,Err(error)=>return Err(error)}; if sub_done {break;}
        }
        let bad_sub_borrow=sub_borrow!=0; if bad_sub_borrow {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    }
    *root_used=0; let mut root_next=0; let mut root_carry=if subtract {1}else{0};
    loop {let root_output=&mut *root; let root_next_ref=&mut root_next; let root_carry_ref=&mut root_carry; let root_used_ref=&mut *root_used;
        let root_shifted=shift_div_remainder_step(root_output,root_work,root_next_ref,root_carry_ref,root_used_ref,cancel); let root_done=match root_shifted {Ok(root_done)=>root_done,Err(error)=>return Err(error)}; if root_done {break;}
    }
    let bad_root_carry=root_carry!=0; if bad_root_carry {return Err(Error::new(ErrorCode::InternalInvariantViolation));} Ok(())
}
