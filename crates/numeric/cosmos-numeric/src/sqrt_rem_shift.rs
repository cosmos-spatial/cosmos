//! R在m+2位工作许可内原地扩为T=4R+c，不复制整片。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use crate::common::{observe,read_u32,write_u32};
/// 真实阶段入口next/used=0、carry=c≤3，后继next≤work_len≤len、used≤next。
/// 每段≤256字，wide≤4β−1<2^34；先短共享读成标量，再同位写，写成功后前进。
/// used只在完整阶段入口清一次，跨段保留；末carry由父核0。先取消，非法状态IIV。
/// Err不签发或续跑；O(min(256,剩余字))时间、O(1)额外空间，独占R/进度，无申请或共享写。
pub(crate) fn shift_sqrt_remainder_step(remainder:&mut[u32],work_len:usize,next:&mut usize,carry:&mut u64,used:&mut usize,cancel:CancellationToken<'_>)->Result<bool> {
    let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let actual=remainder.len(); let bad_work=work_len>actual; if bad_work {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let start=*next; let bad_start=start>work_len; if bad_start {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let bad_used=*used>start; if bad_used {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let carry_start=*carry; let bad_carry=carry_start>3; if bad_carry {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=work_len-start; let small=remaining<256; let count=if small {remaining}else{256}; let stop=start+count;
    loop {
        let active=*next<stop; if !active {break;}
        let index=*next; let read_view=&*remainder; let read=read_u32(read_view,index); let a=match read {Ok(a)=>a,Err(error)=>return Err(error)};
        let a64=a as u64; let old_carry=*carry; let fourfold=4*a64; let wide=fourfold+old_carry;
        let low64=wide&0xffff_ffff; let low=low64 as u32; let new_carry=wide>>32;
        let write_view=&mut *remainder; let written=write_u32(write_view,index,low); match written {Ok(())=>(),Err(error)=>return Err(error)}
        let new_next=index+1; let nonzero=low!=0; if nonzero {*used=new_next;} *next=new_next; *carry=new_carry;
    }
    let finished=*next==work_len; Ok(finished)
}
