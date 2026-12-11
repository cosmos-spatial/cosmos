//! 规范自然数从高位按二位组推进的三槽参考核心。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result,checked::checked_u64_to_usize};
use crate::{NaturalRef,common::{observe,read_u32},div_rem_clear::clear_div_work,sqrt_rem_pair::advance_sqrt_pair};
/// 输入规范、三片已初始化且互不重叠，工作长度来自完整preflight；零仅接受零work合同。
/// 非零先清S/R工作前缀，C每轮覆盖；remaining成功后才前进，position偶数使offset≤30。
/// 成功只回used，不签发借用；P=S²+R与R≤2S由每轮保持。错误立即退出，不恢复半成品。
/// N位时间O(N·ceil((N+4)/64))字工作，额外O(1)，三片合计O(N)位；长段≤256字/对。
/// 无申请、共享可写状态或借用逃逸；输入只读，dirty工作域外不读写。
pub(crate) fn sqrt_rem_work(input:&NaturalRef<'_>,root:&mut[u32],remainder:&mut[u32],threshold:&mut[u32],root_work:usize,remainder_work:usize,threshold_work:usize,cancel:CancellationToken<'_>)->Result<(usize,usize)> {
    let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let input_limbs=input.limbs(); let input_len=input_limbs.len(); let root_actual=root.len(); let remainder_actual=remainder.len(); let threshold_actual=threshold.len();
    let bad_root=root_work>root_actual; if bad_root {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let bad_remainder=remainder_work>remainder_actual; if bad_remainder {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let bad_threshold=threshold_work>threshold_actual; if bad_threshold {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let zero=input_len==0; if zero {let counts=(0,0); return Ok(counts);}
    let mut s_used=0; let mut r_used=0;
    let clear_root=&mut *root; let cleared_root=clear_div_work(clear_root,root_work,cancel); match cleared_root {Ok(())=>(),Err(error)=>return Err(error)}
    let clear_remainder=&mut *remainder; let cleared_remainder=clear_div_work(clear_remainder,remainder_work,cancel); match cleared_remainder {Ok(())=>(),Err(error)=>return Err(error)}
    let mut remaining=input.bit_len();
    loop {
        let active=remaining!=0; if !active {break;}
        let observed_pair=observe(cancel); match observed_pair {Ok(())=>(),Err(error)=>return Err(error)}
        let odd=remaining%2!=0; let take=if odd {1}else{2}; let bad_take=remaining<take; if bad_take {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
        let position=remaining-take; let word64=position/32; let offset64=position%32;
        let converted=checked_u64_to_usize(word64); let index=match converted {Some(index)=>index,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
        let offset=offset64 as u32; let source_read=read_u32(input_limbs,index); let source=match source_read {Ok(source)=>source,Err(error)=>return Err(error)};
        let shifted=source>>offset; let mask=if odd {1_u32}else{3_u32}; let digit_word=shifted&mask; let digit=digit_word as u64;
        let advance_root=&mut *root; let advance_remainder=&mut *remainder; let advance_threshold=&mut *threshold; let s_used_ref=&mut s_used; let r_used_ref=&mut r_used;
        let advanced=advance_sqrt_pair(advance_root,advance_remainder,advance_threshold,root_work,remainder_work,threshold_work,digit,s_used_ref,r_used_ref,cancel); match advanced {Ok(())=>(),Err(error)=>return Err(error)}
        remaining=position;
    }
    let counts=(s_used,r_used); Ok(counts)
}
