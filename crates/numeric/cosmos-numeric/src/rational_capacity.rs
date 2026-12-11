//! 有理规范化的唯一位界、四容量及六槽写前合同。
use crate::{IntegerRef, IntegerSign, NaturalCapacity};
use cosmos_foundation::{Error, ErrorCode, Result, checked::checked_add};
/// 分母先拒零，返回(U,D,K,K+1)，bit(0)=1；加一溢出RCE。
/// O(1)时间/空间，无取消、分配、输入写入或共享可写状态。
pub(crate) fn required_rational_bits(
    numerator: &IntegerRef<'_>,
    denominator: &IntegerRef<'_>,
) -> Result<(u64, u64, u64, u64)> {
    let denominator_sign = denominator.sign();
    let zero_denominator = match denominator_sign {
        IntegerSign::Zero => true,
        IntegerSign::Positive | IntegerSign::Negative => false,
    };
    if zero_denominator {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let numerator_magnitude = numerator.magnitude();
    let denominator_magnitude = denominator.magnitude();
    let numerator_bits = numerator_magnitude.bit_len();
    let denominator_bits = denominator_magnitude.bit_len();
    let numerator_larger = numerator_bits > denominator_bits;
    let value_bits = if numerator_larger {
        numerator_bits
    } else {
        denominator_bits
    };
    let added = checked_add(value_bits, 1);
    let scratch_bits = match added {
        Some(scratch_bits) => scratch_bits,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    let assembled = (numerator_bits, denominator_bits, value_bits, scratch_bits);
    Ok(assembled)
}
/// 规划Qn/Qd/G/XYZ四完整容量；X/Y/Z均使用同一K+1许可。
/// 取整不扩大数学许可，原错误保持；容量不借输入。O(1)，无分配或共享写。
pub fn rational_normalization_capacity(
    numerator: &IntegerRef<'_>,
    denominator: &IntegerRef<'_>,
) -> Result<(
    NaturalCapacity,
    NaturalCapacity,
    NaturalCapacity,
    NaturalCapacity,
)> {
    let requested = required_rational_bits(numerator, denominator);
    let required = match requested {
        Ok(required) => required,
        Err(error) => return Err(error),
    };
    let (numerator_bits, denominator_bits, value_bits, scratch_bits) = required;
    let n_planned = NaturalCapacity::for_max_bits(numerator_bits);
    let n_capacity = match n_planned {
        Ok(n_capacity) => n_capacity,
        Err(error) => return Err(error),
    };
    let d_planned = NaturalCapacity::for_max_bits(denominator_bits);
    let d_capacity = match d_planned {
        Ok(d_capacity) => d_capacity,
        Err(error) => return Err(error),
    };
    let g_planned = NaturalCapacity::for_max_bits(value_bits);
    let g_capacity = match g_planned {
        Ok(g_capacity) => g_capacity,
        Err(error) => return Err(error),
    };
    let s_planned = NaturalCapacity::for_max_bits(scratch_bits);
    let s_capacity = match s_planned {
        Ok(s_capacity) => s_capacity,
        Err(error) => return Err(error),
    };
    let assembled = (n_capacity, d_capacity, g_capacity, s_capacity);
    Ok(assembled)
}
/// 按Qn/Qd/G/XYZ位许可、Qn/Qd/G/X/Y/Z完整初始化长度顺序，首错IIV/None/None。
/// 更大容量要求其完整长度；检查不写六片，不形成有理资格。O(1)，无分配或共享写。
pub(crate) fn check_rational_outputs(
    numerator: &IntegerRef<'_>,
    denominator: &IntegerRef<'_>,
    numerator_output: &[u32],
    denominator_output: &[u32],
    gcd_output: &[u32],
    x: &[u32],
    y: &[u32],
    z: &[u32],
    numerator_capacity: &NaturalCapacity,
    denominator_capacity: &NaturalCapacity,
    gcd_capacity: &NaturalCapacity,
    scratch_capacity: &NaturalCapacity,
) -> Result<()> {
    let requested = required_rational_bits(numerator, denominator);
    let required = match requested {
        Ok(required) => required,
        Err(error) => return Err(error),
    };
    let (n_bits, d_bits, g_bits, s_bits) = required;
    let n_max = numerator_capacity.max_bits();
    let d_max = denominator_capacity.max_bits();
    let g_max = gcd_capacity.max_bits();
    let s_max = scratch_capacity.max_bits();
    let n_short = n_max < n_bits;
    if n_short {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let d_short = d_max < d_bits;
    if d_short {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let g_short = g_max < g_bits;
    if g_short {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let s_short = s_max < s_bits;
    if s_short {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let n_slots = numerator_capacity.limb_capacity();
    let d_slots = denominator_capacity.limb_capacity();
    let g_slots = gcd_capacity.limb_capacity();
    let s_slots = scratch_capacity.limb_capacity();
    let n_len = numerator_output.len();
    let d_len = denominator_output.len();
    let g_len = gcd_output.len();
    let x_len = x.len();
    let y_len = y.len();
    let z_len = z.len();
    let n_len_short = n_len < n_slots;
    if n_len_short {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let d_len_short = d_len < d_slots;
    if d_len_short {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let g_len_short = g_len < g_slots;
    if g_len_short {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let x_len_short = x_len < s_slots;
    if x_len_short {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let y_len_short = y_len < s_slots;
    if y_len_short {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let z_len_short = z_len < s_slots;
    if z_len_short {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    Ok(())
}
