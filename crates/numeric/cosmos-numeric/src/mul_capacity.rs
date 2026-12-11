//! 精确自然数乘法的唯一位界、容量规划及写前许可。
use cosmos_foundation::{Error,ErrorCode,Result,checked::checked_add};
use crate::{NaturalRef,NaturalCapacity};

/// 任一规范空片为零，直接许可1位；非零受检求 U+V，不读取逐字内容。
/// U/V为准确缓存位长；U+V是保守许可，不能改成取整后的机器位数。
/// 溢出为表示容量错误；O(1)时间/空间，无申请、取消、写入或借用逃逸。
pub(crate) fn required_mul_bits(left:&NaturalRef<'_>,right:&NaturalRef<'_>)->Result<u64> {
    let left_limbs=left.limbs(); let right_limbs=right.limbs();
    let left_len=left_limbs.len(); let right_len=right_limbs.len();
    let left_zero=left_len==0; let right_zero=right_len==0; let is_zero=left_zero||right_zero;
    if is_zero {return Ok(1);}
    let left_bits=left.bit_len(); let right_bits=right.bit_len();
    let checked=checked_add(left_bits,right_bits);
    let required=match checked {Some(required)=>required,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    Ok(required)
}

/// 以唯一位界和NaturalCapacity工厂规划完整输出；不取得存储。
/// 两输入可共享别名且只需调用内有效；原错误保持。O(1)，无申请/共享写。
pub fn natural_mul_capacity(left:&NaturalRef<'_>,right:&NaturalRef<'_>)->Result<NaturalCapacity> {
    let requested=required_mul_bits(left,right);
    let required=match requested {Ok(required)=>required,Err(error)=>return Err(error)};
    let planned=NaturalCapacity::for_max_bits(required);
    let capacity=match planned {Ok(capacity)=>capacity,Err(error)=>return Err(error)};
    Ok(capacity)
}

/// 先核数学许可，再核完整初始化容量，返回(max_bits,base_len,work_len)。
/// 非零base_len=n+m−1；只在许可实际提供时使用额外一字，不求n+m。
/// 输出只读长度，取消由外层先观察；许可/容量不足为容量错，关系失配IIV。
/// 零仍完整预检但工作前缀为空。O(1)，不申请、不写入或读取dirty元素。
pub(crate) fn check_mul_output(left:&NaturalRef<'_>,right:&NaturalRef<'_>,output:&[u32],capacity:&NaturalCapacity)->Result<(u64,usize,usize)> {
    let requested=required_mul_bits(left,right);
    let required=match requested {Ok(required)=>required,Err(error)=>return Err(error)};
    let max_bits=capacity.max_bits(); let bits_short=max_bits<required;
    if bits_short {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    let planned_limbs=capacity.limb_capacity(); let actual_limbs=output.len();
    let slots_short=actual_limbs<planned_limbs;
    if slots_short {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    let left_limbs=left.limbs(); let right_limbs=right.limbs();
    let n=left_limbs.len(); let m=right_limbs.len();
    let left_zero=n==0; let right_zero=m==0; let is_zero=left_zero||right_zero;
    let mut base_len=0; let mut work_len=0;
    if !is_zero {
        let bad_n=n>planned_limbs;
        if bad_n {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
        let m_minus_one=m-1; let remaining=planned_limbs-n;
        let bad_tail=m_minus_one>remaining;
        if bad_tail {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
        base_len=n+m_minus_one;
        let top_available=base_len<planned_limbs;
        work_len=if top_available {base_len+1}else{base_len};
    }
    let assembled=(max_bits,base_len,work_len); Ok(assembled)
}
