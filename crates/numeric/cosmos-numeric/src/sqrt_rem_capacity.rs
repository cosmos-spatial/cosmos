//! 平方根唯一三位界、完整容量规划及所有输出的写前许可。
use cosmos_foundation::{Error,ErrorCode,Result,checked::{checked_add,checked_ceil_div,checked_u64_to_usize}};
use crate::{NaturalRef,NaturalCapacity};

/// 规范零返回(1,1,1)；非零N位返回(m,m+2,m+1)，m=ceil(N/2)。
/// 取整及加法受检，失败为表示容量错误；只读输入可别名，O(1)时间/空间，无申请或共享写。
pub(crate) fn required_sqrt_rem_bits(input:&NaturalRef<'_>)->Result<(u64,u64,u64)> {
    let input_limbs=input.limbs(); let input_len=input_limbs.len(); let zero=input_len==0;
    if zero {let assembled=(1,1,1); return Ok(assembled);}
    let n_bits=input.bit_len(); let rounded=checked_ceil_div(n_bits,2); let m=match rounded {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let c_added=checked_add(m,1); let c_bits=match c_added {Some(c_bits)=>c_bits,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let r_added=checked_add(c_bits,1); let r_bits=match r_added {Some(r_bits)=>r_bits,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let assembled=(m,r_bits,c_bits); Ok(assembled)
}
/// 按S/R/C三数学需求规划完整容量，取整不扩数学许可；无申请或取消。
/// 原错误保持，输入只在调用内有效且可共享；O(1)时间/空间，无共享可写状态。
pub fn natural_sqrt_rem_capacity(input:&NaturalRef<'_>)->Result<(NaturalCapacity,NaturalCapacity,NaturalCapacity)> {
    let requested=required_sqrt_rem_bits(input); let required=match requested {Ok(required)=>required,Err(error)=>return Err(error)};
    let (s_bits,r_bits,c_bits)=required;
    let s_planned=NaturalCapacity::for_max_bits(s_bits); let s_capacity=match s_planned {Ok(s_capacity)=>s_capacity,Err(error)=>return Err(error)};
    let r_planned=NaturalCapacity::for_max_bits(r_bits); let r_capacity=match r_planned {Ok(r_capacity)=>r_capacity,Err(error)=>return Err(error)};
    let c_planned=NaturalCapacity::for_max_bits(c_bits); let c_capacity=match c_planned {Ok(c_capacity)=>c_capacity,Err(error)=>return Err(error)};
    let assembled=(s_capacity,r_capacity,c_capacity); Ok(assembled)
}
/// 正工作位界受检取整为字数，避免先加31；两类None均为容量错误。
/// O(1)时间/空间，无申请、借用逃逸或共享状态；零工作由上层单独处理。
pub(crate) fn sqrt_rem_work_words(required:u64)->Result<usize> {
    let rounded=checked_ceil_div(required,32); let word64=match rounded {Some(word64)=>word64,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let converted=checked_u64_to_usize(word64); let words=match converted {Some(words)=>words,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))}; Ok(words)
}
/// 依次核三数学位许可、三完整已初始化容量，再求工作前缀；失败不写任何输出。
/// 返回(S最终界,R最终界,S/R/C工作字数)，非零完成界(m,m+1)，零work均0。
/// 较大capacity不放宽最终界；O(1)时间/空间，无申请，公开父先观察取消。
pub(crate) fn check_sqrt_rem_outputs(input:&NaturalRef<'_>,root:&[u32],remainder:&[u32],threshold:&[u32],root_capacity:&NaturalCapacity,remainder_capacity:&NaturalCapacity,threshold_capacity:&NaturalCapacity)->Result<(u64,u64,usize,usize,usize)> {
    let requested=required_sqrt_rem_bits(input); let required=match requested {Ok(required)=>required,Err(error)=>return Err(error)};
    let (s_required,r_required,c_required)=required;
    let s_max=root_capacity.max_bits(); let r_max=remainder_capacity.max_bits(); let c_max=threshold_capacity.max_bits();
    let s_bits_short=s_max<s_required; if s_bits_short {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    let r_bits_short=r_max<r_required; if r_bits_short {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    let c_bits_short=c_max<c_required; if c_bits_short {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    let s_planned=root_capacity.limb_capacity(); let r_planned=remainder_capacity.limb_capacity(); let c_planned=threshold_capacity.limb_capacity();
    let s_actual=root.len(); let r_actual=remainder.len(); let c_actual=threshold.len();
    let s_slots_short=s_actual<s_planned; if s_slots_short {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    let r_slots_short=r_actual<r_planned; if r_slots_short {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    let c_slots_short=c_actual<c_planned; if c_slots_short {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    let input_limbs=input.limbs(); let input_len=input_limbs.len(); let zero=input_len==0;
    let mut s_work=0; let mut r_work=0; let mut c_work=0;
    if !zero {
        let s_counted=sqrt_rem_work_words(s_required); s_work=match s_counted {Ok(s_work)=>s_work,Err(error)=>return Err(error)};
        let r_counted=sqrt_rem_work_words(r_required); r_work=match r_counted {Ok(r_work)=>r_work,Err(error)=>return Err(error)};
        let c_counted=sqrt_rem_work_words(c_required); c_work=match c_counted {Ok(c_work)=>c_work,Err(error)=>return Err(error)};
    }
    let assembled=(s_required,c_required,s_work,r_work,c_work); Ok(assembled)
}
