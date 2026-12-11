//! 从真实旧根规范前缀构C=4S+1；旧C内容不作为输入。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use crate::common::{observe,read_u32,write_u32};
/// 前件为真实阶段next≤work_len≤len、used≤next，入口next/used=0、carry=1。
/// 每段≤256字，wide=4a+carry≤4β−1<2^34，完整m+1位许可保证末carry=0。
/// 成功写后才前进，used跨段保持；先取消，非法进度IIV，Err不签发结果或续跑。
/// O(min(256,剩余字))时间、O(1)额外空间；旧根只读，C和进度独占，无申请或共享写。
pub(crate) fn make_sqrt_threshold_step(root_prefix:&[u32],threshold:&mut[u32],work_len:usize,next:&mut usize,carry:&mut u64,used:&mut usize,cancel:CancellationToken<'_>)->Result<bool> {
    let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let m=root_prefix.len(); let actual=threshold.len(); let bad_work=work_len>actual; if bad_work {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let bad_root=m>work_len; if bad_root {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let start=*next; let bad_start=start>work_len; if bad_start {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let bad_used=*used>start; if bad_used {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let carry_start=*carry; let bad_carry=carry_start>3; if bad_carry {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=work_len-start; let small=remaining<256; let count=if small {remaining}else{256}; let stop=start+count;
    loop {
        let active=*next<stop; if !active {break;}
        let index=*next; let have_a=index<m; let a=if have_a {let read=read_u32(root_prefix,index); match read {Ok(a)=>a,Err(error)=>return Err(error)}}else{0};
        let a64=a as u64; let old_carry=*carry; let fourfold=4*a64; let wide=fourfold+old_carry;
        let low64=wide&0xffff_ffff; let low=low64 as u32; let new_carry=wide>>32;
        let write_view=&mut *threshold; let written=write_u32(write_view,index,low); match written {Ok(())=>(),Err(error)=>return Err(error)}
        let new_next=index+1; let nonzero=low!=0; if nonzero {*used=new_next;} *next=new_next; *carry=new_carry;
    }
    let finished=*next==work_len; Ok(finished)
}
