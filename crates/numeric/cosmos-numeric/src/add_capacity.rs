//! 加法的唯一保守位界及写前容量检查；数学许可与初始化长度分别核验。

use cosmos_foundation::{Error, ErrorCode, Result, checked::checked_add};
use crate::{NaturalRef, NaturalCapacity};

/// 返回 max(bit(left),bit(right))+1，不设零特例；溢出为表示容量错误。
/// 两输入规范、只读且在调用内有效；零位长仍为 1。O(1) 时间/空间，
/// 无申请、写入、取消或所有权转移；规划与执行必须共享此位界。
pub(crate) fn required_add_bits(left: &NaturalRef<'_>, right: &NaturalRef<'_>) -> Result<u64> {
    let left_bits = left.bit_len();
    let right_bits = right.bit_len();
    let left_larger = left_bits > right_bits;
    let largest = if left_larger { left_bits } else { right_bits };
    let checked = checked_add(largest, 1);
    let required = match checked {
        Some(required) => required,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    Ok(required)
}

/// 规划精确非负加法的保守位许可，成功不保证实际存储可以申请。
/// 输入可只读别名；按唯一位界调用既有容量工厂，原错误保持。
/// 零加零也规划至少两位；O(1) 时间/空间，无申请、写入或取消状态。
pub fn natural_add_capacity(left: &NaturalRef<'_>, right: &NaturalRef<'_>) -> Result<NaturalCapacity> {
    let requested = required_add_bits(left, right);
    let required = match requested { Ok(required) => required, Err(error) => return Err(error) };
    let planned = NaturalCapacity::for_max_bits(required);
    let capacity = match planned { Ok(capacity) => capacity, Err(error) => return Err(error) };
    Ok(capacity)
}

/// 写前分别核数学位许可与完整初始化字容量，不足返回表示容量错误。
/// 不读写输出元素；取整后的额外机器位不扩大 max_bits。上层已先取消。
/// O(1) 时间/空间，无申请、权限转移或持久借用，成功返回原 max_bits。
pub(crate) fn check_add_output(left: &NaturalRef<'_>, right: &NaturalRef<'_>, output: &[u32], capacity: &NaturalCapacity) -> Result<u64> {
    let requested = required_add_bits(left, right);
    let required = match requested { Ok(required) => required, Err(error) => return Err(error) };
    let max_bits = capacity.max_bits();
    let bits_short = max_bits < required;
    if bits_short { return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)); }
    let planned_limbs = capacity.limb_capacity();
    let actual_limbs = output.len();
    let slots_short = actual_limbs < planned_limbs;
    if slots_short { return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)); }
    Ok(max_bits)
}
