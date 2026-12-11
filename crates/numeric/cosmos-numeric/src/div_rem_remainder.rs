//! 一个完整余数位轮：移位、规范比较、至多一次减法。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use crate::{common::observe,div_rem_shift::shift_div_remainder_step,div_rem_compare::compare_div_remainder,div_rem_sub::sub_div_remainder_step};

/// 前件0≤R<d、bit∈{0,1}，D+1许可覆盖t=2R+bit<2d。
/// 每完整移位/减法起点used重置一次，末carry/borrow必0；返回是否减d的商位。
/// 取消/错误立即退出，半成品不完成或续跑；每内部step≤256字/对。
/// 时间O(work_len+d.len)、额外O(1)，d共享只读，R/used独占，无申请/借用逃逸。
pub(crate) fn advance_div_remainder(divisor:&[u32],remainder:&mut[u32],work_len:usize,bit:u64,used:&mut usize,cancel:CancellationToken<'_>)->Result<bool> {
    let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let bad_bit=bit>1; if bad_bit {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    *used=0; let mut shift_next=0; let mut shift_carry=bit;
    loop {let shift_output=&mut *remainder; let shift_next_ref=&mut shift_next; let shift_carry_ref=&mut shift_carry; let shift_used_ref=&mut *used;
        let shifted=shift_div_remainder_step(shift_output,work_len,shift_next_ref,shift_carry_ref,shift_used_ref,cancel);
        let shift_done=match shifted {Ok(shift_done)=>shift_done,Err(error)=>return Err(error)}; if shift_done {break;}
    }
    let bad_shift_carry=shift_carry!=0; if bad_shift_carry {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let compare_view=&*remainder; let compared=compare_div_remainder(compare_view,*used,divisor,cancel); let order=match compared {Ok(order)=>order,Err(error)=>return Err(error)};
    let subtract=match order {Ordering::Less=>false,Ordering::Equal=>true,Ordering::Greater=>true};
    if subtract {*used=0; let mut sub_next=0; let mut sub_borrow=0;
        loop {let sub_output=&mut *remainder; let sub_next_ref=&mut sub_next; let sub_borrow_ref=&mut sub_borrow; let sub_used_ref=&mut *used;
            let subtracted=sub_div_remainder_step(divisor,sub_output,work_len,sub_next_ref,sub_borrow_ref,sub_used_ref,cancel);
            let sub_done=match subtracted {Ok(sub_done)=>sub_done,Err(error)=>return Err(error)}; if sub_done {break;}
        }
        let bad_sub_borrow=sub_borrow!=0; if bad_sub_borrow {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    }
    Ok(subtract)
}
