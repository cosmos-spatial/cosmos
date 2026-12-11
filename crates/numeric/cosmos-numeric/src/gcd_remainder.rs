//! 复用08G私有None商链，无商存储、owner或隐藏完整商计算。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use crate::{NaturalRef,NaturalCapacity,common::observe,div_rem_capacity::{required_div_bits,div_remainder_words},div_rem_work::divide_work,div_rem_finish::finish_div_value};

/// 输入规范、除数非零，output独占且有共同K+1许可及完整初始化长度。
/// 完整None求余及规范检查成功才返回used；q_used=0仅表示没有写商。
/// 零被除数实际work=0，不读清dirty尾。失败不交值、不续跑或轮转。
/// 多字时间 O((max(U−D+1,0)+1)·R_work)，U/D 为被除数和除数位数。
/// 单字时间 O(被除数字数)。额外空间 O(1)，内部每≤256字观察取消，无申请或共享写。
pub(crate) fn gcd_remainder(dividend:&NaturalRef<'_>,divisor:&NaturalRef<'_>,output:&mut[u32],scratch_capacity:&NaturalCapacity,cancel:CancellationToken<'_>)->Result<usize> {
    let observed=observe(cancel); match observed {Ok(())=>(),Err(error)=>return Err(error)}
    let requested=required_div_bits(dividend,divisor); let required=match requested {Ok(required)=>required,Err(error)=>return Err(error)};
    let r_required=required.1; let max_bits=scratch_capacity.max_bits(); let bits_short=r_required>max_bits;
    if bits_short {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let planned=scratch_capacity.limb_capacity(); let actual=output.len(); let slots_short=planned>actual;
    if slots_short {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let input_limbs=dividend.limbs(); let n=input_limbs.len(); let zero=n==0; let r_work;
    if zero {r_work=0;}else{let counted=div_remainder_words(r_required); r_work=match counted {Ok(r_work)=>r_work,Err(error)=>return Err(error)};}
    let work_output=&mut *output; let work_option:Option<&mut[u32]>=None;
    let worked=divide_work(dividend,divisor,work_option,work_output,r_work,cancel); let counts=match worked {Ok(counts)=>counts,Err(error)=>return Err(error)};
    let (q_used,r_used)=counts; let bad_q=q_used!=0; if bad_q {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let finish_output=&mut *output; let completed=finish_div_value(finish_output,r_work,r_used,max_bits,cancel);
    match completed {Ok(_)=>Ok(r_used),Err(error)=>Err(error)}
}
