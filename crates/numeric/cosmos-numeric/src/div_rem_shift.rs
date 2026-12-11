//! R在D+1许可内原地移一位；逐段重建规范used，不申请额外R副本。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use crate::common::{observe,read_u32,write_u32};

/// 前件为真实位轮进度，next≤work_len≤len、used≤next、carry≤1。
/// 阶段开始used清零一次；每段至多256字，wide=2a+carry≤2β−1，u64准确。
/// 单字先共享读后结束再覆写，成功写后更新used/next/carry；完整末carry由父核0。
/// 取消先观察，非法进度IIV；Err不签发结果或续跑。O(min(256,剩余字))时间、
/// O(1)额外空间，独占R与进度，无共享可写状态或借用逃逸。
pub(crate) fn shift_div_remainder_step(remainder:&mut[u32],work_len:usize,next:&mut usize,carry:&mut u64,used:&mut usize,cancel:CancellationToken<'_>)->Result<bool> {
    let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let actual=remainder.len(); let bad_work=work_len>actual; if bad_work {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let start=*next; let bad_start=start>work_len; if bad_start {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let bad_used=*used>start; if bad_used {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let carry_start=*carry; let bad_carry=carry_start>1; if bad_carry {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=work_len-start; let small=remaining<256; let count=if small {remaining}else{256}; let stop=start+count;
    loop {
        let active=*next<stop; if !active {break;}
        let index=*next; let read_view=&*remainder; let read=read_u32(read_view,index); let a=match read {Ok(a)=>a,Err(error)=>return Err(error)};
        let a64=a as u64; let old_carry=*carry; let twice=2*a64; let wide=twice+old_carry;
        let low64=wide&0xffff_ffff; let low=low64 as u32; let new_carry=wide>>32;
        let write_view=&mut *remainder; let written=write_u32(write_view,index,low); match written {Ok(())=>(),Err(error)=>return Err(error)}
        let new_next=index+1; let nonzero=low!=0; if nonzero {*used=new_next;} *next=new_next; *carry=new_carry;
    }
    let finished=*next==work_len; Ok(finished)
}
