//! 两次自然平方根逐槽最大需求及完整写前预检。
use cosmos_foundation::{Error,ErrorCode,Result};
use crate::{RationalRef,NaturalCapacity,sqrt_rem_capacity::required_sqrt_rem_bits};

/// 逐槽取分子/分母真实需求最大值；零0/1仍为(1,3,2)，不复制平方根公式。
/// 输入须有规范资格，仅调用期借用；O(1)时间/空间，无申请、写入或共享可变状态。
/// 子查询表达错误原样返回，三元次序固定S/R/C。
pub(crate) fn required_rational_square_bits(input:&RationalRef<'_,'_>)->Result<(u64,u64,u64)> {
    let numerator=input.numerator();let magnitude=numerator.magnitude();let denominator=input.denominator();
    let n_requested=required_sqrt_rem_bits(magnitude);let n_required=match n_requested {Ok(required)=>required,Err(error)=>return Err(error)};
    let (ns,nr,nc)=n_required;
    let d_requested=required_sqrt_rem_bits(denominator);let d_required=match d_requested {Ok(required)=>required,Err(error)=>return Err(error)};
    let (ds,dr,dc)=d_required;
    let s_larger=ns>ds;let s_bits=if s_larger {ns}else{ds};
    let r_larger=nr>dr;let r_bits=if r_larger {nr}else{dr};
    let c_larger=nc>dc;let c_bits=if c_larger {nc}else{dc};
    let assembled=(s_bits,r_bits,c_bits);Ok(assembled)
}
/// 以唯一工厂分别规划S/R/C，完整容量不借输入；不取得存储。
/// O(1)时间/空间，无取消或共享写；全部下层错误保持，不能按快捷分类省略容量。
pub fn rational_square_capacity(input:&RationalRef<'_,'_>)->Result<(NaturalCapacity,NaturalCapacity,NaturalCapacity)> {
    let requested=required_rational_square_bits(input);let required=match requested {Ok(required)=>required,Err(error)=>return Err(error)};
    let (s_bits,r_bits,c_bits)=required;
    let s_planned=NaturalCapacity::for_max_bits(s_bits);let s_capacity=match s_planned {Ok(capacity)=>capacity,Err(error)=>return Err(error)};
    let r_planned=NaturalCapacity::for_max_bits(r_bits);let r_capacity=match r_planned {Ok(capacity)=>capacity,Err(error)=>return Err(error)};
    let c_planned=NaturalCapacity::for_max_bits(c_bits);let c_capacity=match c_planned {Ok(capacity)=>capacity,Err(error)=>return Err(error)};
    let assembled=(s_capacity,r_capacity,c_capacity);Ok(assembled)
}
/// 先依次核三位许可，再依次核三声明完整初始化长度；失败所有工作片保持。
/// 负数/零也必须经过此门；不足统一空上下文IIV，表达错误保持RCE。
/// 只读长度不读dirty元素，O(1)时间/空间，无申请、写入或借用逃逸。
pub(crate) fn check_rational_square_scratch(input:&RationalRef<'_,'_>,root:&[u32],remainder:&[u32],threshold:&[u32],
    root_capacity:&NaturalCapacity,remainder_capacity:&NaturalCapacity,threshold_capacity:&NaturalCapacity)->Result<()> {
    let requested=required_rational_square_bits(input);let required=match requested {Ok(required)=>required,Err(error)=>return Err(error)};
    let (s_required,r_required,c_required)=required;
    let s_max=root_capacity.max_bits();let r_max=remainder_capacity.max_bits();let c_max=threshold_capacity.max_bits();
    let s_short=s_max<s_required;if s_short {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let r_short=r_max<r_required;if r_short {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let c_short=c_max<c_required;if c_short {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let s_planned=root_capacity.limb_capacity();let r_planned=remainder_capacity.limb_capacity();let c_planned=threshold_capacity.limb_capacity();
    let s_actual=root.len();let r_actual=remainder.len();let c_actual=threshold.len();
    let s_slots_short=s_actual<s_planned;if s_slots_short {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let r_slots_short=r_actual<r_planned;if r_slots_short {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let c_slots_short=c_actual<c_planned;if c_slots_short {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    Ok(())
}
