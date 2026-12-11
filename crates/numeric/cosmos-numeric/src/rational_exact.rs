//! 双精确商的共同余数核验，返回寿命只绑定商输出。
use crate::{NaturalCapacity, NaturalRef, div_rem_natural};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
/// 对规范自然数执行真实商余，只有余数规范片实际为空才交付商。
/// 余数非空IIV，不补取消覆盖原错；其他错误原样传播，无半商资格。
/// Q与R完整初始化、彼此独占且不交活输入；R借用在返回时结束，可顺序复用。
/// 时间O(K²)、存储O(K)位、控制O(1)，K为输入最大位长；零被除数沿真实零路径。
/// 不分配或共享写，取消沿底层商余观察，不规定一般负数除法的舍入方向。
pub(crate) fn exact_rational_quotient<'q>(
    dividend: &NaturalRef<'_>,
    divisor: &NaturalRef<'_>,
    quotient: &'q mut [u32],
    remainder: &mut [u32],
    quotient_capacity: &NaturalCapacity,
    remainder_capacity: &NaturalCapacity,
    cancel: CancellationToken<'_>,
) -> Result<NaturalRef<'q>> {
    let quotient_work: &'q mut [u32] = quotient;
    let remainder_work = &mut *remainder;
    let divided = div_rem_natural(
        dividend,
        divisor,
        quotient_work,
        remainder_work,
        quotient_capacity,
        remainder_capacity,
        cancel,
    );
    let pair = match divided {
        Ok(pair) => pair,
        Err(error) => return Err(error),
    };
    let (quotient_value, remainder_value) = pair;
    let remainder_ref = &remainder_value;
    let remainder_limbs = remainder_ref.limbs();
    let remainder_len = remainder_limbs.len();
    let nonzero_remainder = remainder_len != 0;
    if nonzero_remainder {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    Ok(quotient_value)
}
