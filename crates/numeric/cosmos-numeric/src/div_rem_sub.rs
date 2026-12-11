//! R暂存≥d时的原地一次精确减法，保留b+borrow=β的完整u64。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use crate::common::{observe,read_u32,write_u32};

/// 前件R≥d、规范d和真实段进度；阶段起点used/next/borrow仅一次置0。
/// 已处理低i字保持A_i−B_i=O_i−borrow·β^i，高字未改；sub≤β不截u32。
/// 每段至多256字；成功写后才更新进度，完整末borrow由父核0。先取消，范围/
/// 状态失配IIV；Err不交数学值或续跑。时间O(min(256,剩余字))、额外O(1)，
/// d只读，R和进度独占；无申请、共享可写状态或借用逃逸。
pub(crate) fn sub_div_remainder_step(divisor:&[u32],remainder:&mut[u32],work_len:usize,next:&mut usize,borrow:&mut u64,used:&mut usize,cancel:CancellationToken<'_>)->Result<bool> {
    let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let m=divisor.len(); let actual=remainder.len(); let bad_work=work_len>actual; if bad_work {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let bad_divisor=m>work_len; if bad_divisor {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let start=*next; let bad_start=start>work_len; if bad_start {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let bad_used=*used>start; if bad_used {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let borrow_start=*borrow; let bad_borrow=borrow_start>1; if bad_borrow {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=work_len-start; let small=remaining<256; let count=if small {remaining}else{256}; let stop=start+count;
    loop {
        let active=*next<stop; if !active {break;}
        let index=*next; let read_view=&*remainder; let left_read=read_u32(read_view,index); let a=match left_read {Ok(a)=>a,Err(error)=>return Err(error)};
        let have_b=index<m; let b=if have_b {let right_read=read_u32(divisor,index); match right_read {Ok(b)=>b,Err(error)=>return Err(error)}}else{0};
        let a64=a as u64; let b64=b as u64; let old_borrow=*borrow; let sub=b64+old_borrow; let needs_borrow=a64<sub;
        let low64; let new_borrow;
        if needs_borrow {let augmented=a64+0x1_0000_0000; low64=augmented-sub; new_borrow=1;} else {low64=a64-sub; new_borrow=0;}
        let low=low64 as u32; let write_view=&mut *remainder; let written=write_u32(write_view,index,low); match written {Ok(())=>(),Err(error)=>return Err(error)}
        let new_next=index+1; let nonzero=low!=0; if nonzero {*used=new_next;} *next=new_next; *borrow=new_borrow;
    }
    let finished=*next==work_len; Ok(finished)
}
