//! 非负减法以左值准确位长规划；位许可与初始化容量独立写前核验。

use cosmos_foundation::{Error, ErrorCode, Result};
use crate::{NaturalRef, NaturalCapacity};

/// 以 bit(left) 规划减法输出容量，零位长仍为 1；原工厂错误保持。
/// 输入规范且在调用内只读有效，不加一或按结果零缩小许可。
/// 固定 O(1) 时间/空间，无申请、取消、写入或所有权转移。
pub fn natural_sub_capacity(left: &NaturalRef<'_>) -> Result<NaturalCapacity> {
    let required = left.bit_len();
    let planned = NaturalCapacity::for_max_bits(required);
    let capacity = match planned { Ok(capacity) => capacity, Err(error) => return Err(error) };
    Ok(capacity)
}

/// 写前分别核 bit(left) 数学许可与完整初始化字容量，返回原 max_bits。
/// 不比较输入或读取/写入输出元素；上层已先观察取消。位许可不足优先于
/// 初始化长度不足，均为表示容量错误。O(1) 时间/空间，无申请或借用逃逸。
pub(crate) fn check_sub_output(left: &NaturalRef<'_>, output: &[u32], capacity: &NaturalCapacity) -> Result<u64> {
    let required = left.bit_len();
    let max_bits = capacity.max_bits();
    let bits_short = max_bits < required;
    if bits_short { return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)); }
    let planned_limbs = capacity.limb_capacity();
    let actual_limbs = output.len();
    let slots_short = actual_limbs < planned_limbs;
    if slots_short { return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)); }
    Ok(max_bits)
}
