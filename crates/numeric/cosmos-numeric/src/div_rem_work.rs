//! 商余共用核心，None 不物化商。非零单字除数逐字处理，其余使用逐位递推。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result,checked::checked_u64_to_usize};
use core::num::NonZeroU32;
use crate::{NaturalRef,common::{observe,read_u32},div_rem_clear::clear_div_work,div_rem_remainder::advance_div_remainder,div_rem_quotient::write_div_quotient_bit};
use crate::div_rem_word::divide_word;
use crate::div_rem_prefix::init_div_prefix;

/// 前件规范u、非零d，R工作许可D+1且完整初始化；Some商有输入字数容量。
/// 多字除数先清零工作前缀，以必小于 d 的高位前缀作为初始余数。
/// 处理 k 个高位后，P_k=q_k*d+r_k、0≤r_k<d，Q 物理值为 q_k·2^remaining。
/// 取位、进入余数步骤及提交前观察取消，整位成功才减少 remaining。
/// 单字除数从最高字逐字覆盖商，未处理的低字可保留旧值。每字读取及提交前观察取消。
/// 两种分支中，Some 的首个非零商位或商字决定 q_used。None 不清、读或写商，q_used 恒为 0。
/// 所有 Err 立即终止，
/// 不完成或续跑；返回只含used，不逃逸借用。单字除数时间 O(n+R_work)，
/// 多字除数时间 O((s+1)·R_work+n)。s=max(U−D+1,0)，U/D 是被除数/除数位数，
/// n 是被除数字数，R_work 是余数工作字数，额外 O(1)，
/// 无申请、共享可写状态，输入只读可别名，Q/R排他；每内部步骤≤256字/对。
pub(crate) fn divide_work(dividend:&NaturalRef<'_>,divisor:&NaturalRef<'_>,mut quotient:Option<&mut[u32]>,remainder:&mut[u32],remainder_work:usize,cancel:CancellationToken<'_>)->Result<(usize,usize)> {
    let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let dividend_limbs=dividend.limbs(); let divisor_limbs=divisor.limbs(); let n=dividend_limbs.len(); let m=divisor_limbs.len(); let actual=remainder.len();
    let zero_divisor=m==0; let bad_work=remainder_work>actual; let zero_dividend=n==0; let bad_zero=zero_dividend&&remainder_work!=0; let bad_span=!zero_dividend&&m>remainder_work;
    if zero_divisor||bad_work||bad_zero||bad_span {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let mut q_used=0; if zero_dividend {return Ok((0,0));}
    if let [digit] = divisor_limbs {
        let divisor = NonZeroU32::new(*digit)
            .ok_or_else(|| Error::new(ErrorCode::InternalInvariantViolation))?;
        return divide_word(dividend_limbs, divisor, quotient, remainder, remainder_work, cancel);
    }
    let quotient_ref=&mut quotient;
    match quotient_ref {Some(q_slot)=>{let q_read=&**q_slot; let q_actual=q_read.len(); let bad_q=q_actual<n; if bad_q {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
        let q_output=&mut **q_slot; let q_cleared=clear_div_work(q_output,n,cancel); match q_cleared {Ok(())=>(),Err(error)=>return Err(error)}},None=>()}
    let r_output=&mut *remainder; let r_cleared=clear_div_work(r_output,remainder_work,cancel); match r_cleared {Ok(())=>(),Err(error)=>return Err(error)}
    let dividend_bits = dividend.bit_len();
    let limit = divisor.bit_len() - 1;
    let keep = if dividend_bits < limit { dividend_bits } else { limit };
    let mut remaining = dividend_bits - keep;
    // 保留的位数小于除数位长，所以初始商为零，R 是准确的已处理前缀。
    let mut r_used = init_div_prefix(dividend_limbs, remaining, keep, remainder, remainder_work, cancel)?;
    if remaining == 0 { observe(cancel)?; }
    loop {let active=remaining>0; if !active {break;}
        let observed_bit=observe(cancel); match observed_bit {Ok(())=>(),Err(error)=>return Err(error)}
        let position=remaining-1; let word64=position/32; let offset64=position%32; let converted=checked_u64_to_usize(word64);
        let index=match converted {Some(index)=>index,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))}; let offset=offset64 as u32;
        let source_read=read_u32(dividend_limbs,index); let source=match source_read {Ok(source)=>source,Err(error)=>return Err(error)};
        let shifted=source>>offset; let bit_word=shifted&1; let bit=bit_word as u64;
        let advance_output=&mut *remainder; let used_ref=&mut r_used; let advanced=advance_div_remainder(divisor_limbs,advance_output,remainder_work,bit,used_ref,cancel);
        let set=match advanced {Ok(set)=>set,Err(error)=>return Err(error)};
        let commit_observed=observe(cancel); match commit_observed {Ok(())=>(),Err(error)=>return Err(error)}
        let quotient_write_ref=&mut quotient;
        match quotient_write_ref {Some(q_write_slot)=>{let q_write_output=&mut **q_write_slot; let q_used_ref=&mut q_used; let written=write_div_quotient_bit(q_write_output,index,offset,set,q_used_ref); match written {Ok(())=>(),Err(error)=>return Err(error)}},None=>()}
        remaining=position;
    }
    let assembled=(q_used,r_used); Ok(assembled)
}
