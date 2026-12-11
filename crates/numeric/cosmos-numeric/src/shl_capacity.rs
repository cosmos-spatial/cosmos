//! 精确左移唯一位界、容量规划和写前许可检查。

use cosmos_foundation::{Error, ErrorCode, Result, checked::checked_add};
use crate::{NaturalRef, NaturalCapacity};

/// 零返回1，非零返回受检的 bit(value)+shift；不以bit_len1判零。
/// 输入是调用内有效的规范只读借用。零不遍历/分解shift，任意shift均
/// O(1)；位界溢出为表示容量错误。无申请、写入、取消或所有权转移。
pub(crate) fn required_shl_bits(value: &NaturalRef<'_>, shift: u64) -> Result<u64> {
    let limbs = value.limbs();
    let n = limbs.len();
    let empty = n == 0;
    if empty { return Ok(1); }
    let bits = value.bit_len();
    let checked = checked_add(bits, shift);
    let required = match checked { Some(required) => required, None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)) };
    Ok(required)
}

/// 沿唯一位界和NaturalCapacity工厂规划完整输出，不保证实际申请成功。
/// 零任意shift均O(1)，非零位界溢出返回表示容量错误，原工厂错误保持。
/// 输入只读有效到调用结束，无申请、取消、共享写或借用逃逸。
pub fn natural_shl_capacity(value: &NaturalRef<'_>, shift: u64) -> Result<NaturalCapacity> {
    let requested = required_shl_bits(value, shift);
    let required = match requested { Ok(required) => required, Err(error) => return Err(error) };
    let planned = NaturalCapacity::for_max_bits(required);
    let capacity = match planned { Ok(capacity) => capacity, Err(error) => return Err(error) };
    Ok(capacity)
}

/// 先核数学位许可，再核完整初始化容量，均不足时返回表示容量错误。
/// 调用者已经观察取消；output只借长度，不读元素、不写入。O(1)时间/
/// 空间，无申请；零仍要求完整规划容量，取整槽不能代替数学许可。
pub(crate) fn check_shl_output(value: &NaturalRef<'_>, shift: u64, output: &[u32], capacity: &NaturalCapacity) -> Result<u64> {
    let requested = required_shl_bits(value, shift);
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
