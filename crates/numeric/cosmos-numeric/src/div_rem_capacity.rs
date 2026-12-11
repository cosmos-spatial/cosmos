//! 商余唯一位界、双容量规划和全部写前许可；不申请存储。
use cosmos_foundation::{Error,ErrorCode,Result,checked::{checked_add,checked_ceil_div,checked_u64_to_usize}};
use crate::{NaturalRef,NaturalCapacity};

/// 先拒除零IIV；0/d返回(1,1)，不求D+1；非零返回(U,D+1)。
/// 位界溢出为表示容量错误；规范输入只读可别名，O(1)时间/空间，无申请或共享写。
pub(crate) fn required_div_bits(dividend:&NaturalRef<'_>,divisor:&NaturalRef<'_>)->Result<(u64,u64)> {
    let divisor_limbs=divisor.limbs(); let divisor_len=divisor_limbs.len(); let zero_divisor=divisor_len==0;
    if zero_divisor {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let dividend_limbs=dividend.limbs(); let dividend_len=dividend_limbs.len(); let zero_dividend=dividend_len==0;
    if zero_dividend {return Ok((1,1));}
    let u_bits=dividend.bit_len(); let d_bits=divisor.bit_len(); let added=checked_add(d_bits,1);
    let r_bits=match added {Some(r_bits)=>r_bits,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let assembled=(u_bits,r_bits); Ok(assembled)
}

/// 按唯一数学位界分别规划商和余数的完整容量；取整不扩数学许可。
/// 原错误保持，输入仅调用内有效，可共享别名；O(1)时间/空间，无申请/取消/共享写。
pub fn natural_div_rem_capacity(dividend:&NaturalRef<'_>,divisor:&NaturalRef<'_>)->Result<(NaturalCapacity,NaturalCapacity)> {
    let requested=required_div_bits(dividend,divisor);
    let required=match requested {Ok(required)=>required,Err(error)=>return Err(error)};
    let (q_bits,r_bits)=required;
    let q_planned=NaturalCapacity::for_max_bits(q_bits); let q_capacity=match q_planned {Ok(q_capacity)=>q_capacity,Err(error)=>return Err(error)};
    let r_planned=NaturalCapacity::for_max_bits(r_bits); let r_capacity=match r_planned {Ok(r_capacity)=>r_capacity,Err(error)=>return Err(error)};
    let assembled=(q_capacity,r_capacity); Ok(assembled)
}

/// 将正的R工作位界受检取整并转换机器字数；两类失败均为容量错误。
/// 不先加31；O(1)时间/空间，无申请、借用或共享状态。
pub(crate) fn div_remainder_words(required:u64)->Result<usize> {
    let rounded=checked_ceil_div(required,32); let word64=match rounded {Some(word64)=>word64,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let converted=checked_u64_to_usize(word64); let words=match converted {Some(words)=>words,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))}; Ok(words)
}

/// 依次核两数学许可、两完整初始化容量，再求工作字数；失败保持所有输出内容。
/// 返回(q_max,r_max,q_work,r_work)，零时两work均0；容量不足返回容量错误。
/// 输入规范、输出长度只读；O(1)时间/空间，无申请，入口取消由公开父负责。
pub(crate) fn check_div_outputs(dividend:&NaturalRef<'_>,divisor:&NaturalRef<'_>,quotient:&[u32],remainder:&[u32],quotient_capacity:&NaturalCapacity,remainder_capacity:&NaturalCapacity)->Result<(u64,u64,usize,usize)> {
    let requested=required_div_bits(dividend,divisor); let required=match requested {Ok(required)=>required,Err(error)=>return Err(error)};
    let (q_required,r_required)=required;
    let q_max=quotient_capacity.max_bits(); let r_max=remainder_capacity.max_bits();
    let q_bits_short=q_max<q_required; if q_bits_short {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    let r_bits_short=r_max<r_required; if r_bits_short {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    let q_planned=quotient_capacity.limb_capacity(); let r_planned=remainder_capacity.limb_capacity();
    let q_actual=quotient.len(); let r_actual=remainder.len();
    let q_slots_short=q_actual<q_planned; if q_slots_short {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    let r_slots_short=r_actual<r_planned; if r_slots_short {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    let input_limbs=dividend.limbs(); let q_work=input_limbs.len(); let zero=q_work==0; let mut r_work=0;
    if !zero {let counted=div_remainder_words(r_required); r_work=match counted {Ok(r_work)=>r_work,Err(error)=>return Err(error)};}
    let assembled=(q_max,r_max,q_work,r_work); Ok(assembled)
}
