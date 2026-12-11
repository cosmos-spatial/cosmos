//! 交叉积的符号裁决；只在幅值关系已知后使用自然数减法。
use core::cmp::Ordering;
use crate::{IntegerSign, NaturalRef, add_natural, sub_natural, compare_natural,
    natural_add_capacity, natural_sub_capacity};
use cosmos_foundation::{CancellationToken, Result};

/// 返回两带符号幅值的准确和，零幅值只配 Zero；输出不交输入。
/// n 为最大字数，O(n) 时间、O(1) 控制；不分配，取消/底层错误原传。
pub(crate) fn signed_sum<'a>(
    left: &NaturalRef<'_>,
    left_sign: IntegerSign,
    right: &NaturalRef<'_>,
    right_sign: IntegerSign,
    output: &'a mut [u32],
    cancel: CancellationToken<'_>,
) -> Result<(IntegerSign, NaturalRef<'a>)> {
    match (left_sign, right_sign) {
        (IntegerSign::Zero, _) | (_, IntegerSign::Zero)
        | (IntegerSign::Positive, IntegerSign::Positive)
        | (IntegerSign::Negative, IntegerSign::Negative) => {
            let capacity = natural_add_capacity(left, right)?;
            let value = add_natural(left, right, output, &capacity, cancel)?;
            let sign = if matches!(left_sign, IntegerSign::Zero) { right_sign } else { left_sign };
            Ok((sign, value))
        }
        _ => {
            // 异号时只用大减小，符号归较大幅值；相等显式交付唯一零。
            let order = compare_natural(left, right, cancel)?;
            let (greater, lesser, sign) = match order {
                Ordering::Less => (right, left, right_sign),
                Ordering::Equal => (left, right, IntegerSign::Zero),
                Ordering::Greater => (left, right, left_sign),
            };
            let capacity = natural_sub_capacity(greater)?;
            let value = sub_natural(greater, lesser, output, &capacity, cancel)?;
            Ok((sign, value))
        }
    }
}

/// 取反符号；精确保留唯一零，O(1)，无共享写或资源操作。
pub(crate) fn negate(sign: IntegerSign) -> IntegerSign {
    match sign {
        IntegerSign::Negative => IntegerSign::Positive,
        IntegerSign::Zero => IntegerSign::Zero,
        IntegerSign::Positive => IntegerSign::Negative,
    }
}
