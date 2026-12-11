//! gcd 唯一位界、G和三等容量工作槽规划及全部写前检查。
use cosmos_foundation::{Error,ErrorCode,Result,checked::checked_add};
use crate::{NaturalRef,NaturalCapacity};

/// K=max(bit(left),bit(right))且bit(0)=1，返回(K,K+1)。
/// 加一受检，溢出为表示容量错误；O(1)时间/空间，无分配、取消或共享写。
pub(crate) fn required_gcd_bits(left:&NaturalRef<'_>,right:&NaturalRef<'_>)->Result<(u64,u64)> {
    let left_bits=left.bit_len(); let right_bits=right.bit_len(); let left_larger=left_bits>right_bits;
    let value_bits=if left_larger {left_bits}else{right_bits}; let added=checked_add(value_bits,1);
    let scratch_bits=match added {Some(scratch_bits)=>scratch_bits,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let assembled=(value_bits,scratch_bits); Ok(assembled)
}

/// 规划独立G的K位和X/Y/R共同的K+1位完整初始化容量。
/// 零零也统一规划，不排序；取整不扩数学许可。原错误保持，输入可只读别名。
/// O(1)时间/空间，无申请或共享可写状态，容量不借输入。
pub fn natural_gcd_capacity(left:&NaturalRef<'_>,right:&NaturalRef<'_>)->Result<(NaturalCapacity,NaturalCapacity)> {
    let requested=required_gcd_bits(left,right); let required=match requested {Ok(required)=>required,Err(error)=>return Err(error)};
    let (value_bits,scratch_bits)=required;
    let g_planned=NaturalCapacity::for_max_bits(value_bits); let g_capacity=match g_planned {Ok(g_capacity)=>g_capacity,Err(error)=>return Err(error)};
    let s_planned=NaturalCapacity::for_max_bits(scratch_bits); let s_capacity=match s_planned {Ok(s_capacity)=>s_capacity,Err(error)=>return Err(error)};
    let assembled=(g_capacity,s_capacity); Ok(assembled)
}

/// 先核两位许可，再核四个完整初始化片长；不足IIV且写前拒绝。
/// 返回(value_bits,output_max_bits)，较大capacity要求其完整长度。
/// O(1)时间/空间，无申请或共享写；输出互斥由安全可变借用维护。
pub(crate) fn check_gcd_outputs(left:&NaturalRef<'_>,right:&NaturalRef<'_>,output:&[u32],x:&[u32],y:&[u32],r:&[u32],output_capacity:&NaturalCapacity,scratch_capacity:&NaturalCapacity)->Result<(u64,u64)> {
    let requested=required_gcd_bits(left,right); let required=match requested {Ok(required)=>required,Err(error)=>return Err(error)};
    let (value_bits,scratch_bits)=required; let g_max=output_capacity.max_bits(); let s_max=scratch_capacity.max_bits();
    let g_bits_short=g_max<value_bits; let s_bits_short=s_max<scratch_bits;
    if g_bits_short||s_bits_short {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let g_slots=output_capacity.limb_capacity(); let s_slots=scratch_capacity.limb_capacity();
    let g_actual=output.len(); let x_actual=x.len(); let y_actual=y.len(); let r_actual=r.len();
    let g_slots_short=g_actual<g_slots; let x_slots_short=x_actual<s_slots; let y_slots_short=y_actual<s_slots; let r_slots_short=r_actual<s_slots;
    if g_slots_short||x_slots_short||y_slots_short||r_slots_short {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let assembled=(value_bits,g_max); Ok(assembled)
}
