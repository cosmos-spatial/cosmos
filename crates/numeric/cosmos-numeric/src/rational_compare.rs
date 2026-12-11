//! 规范有理数的可靠符号分流、精确交叉积及双负反序。
use crate::{IntegerSign, NaturalCapacity, RationalRef, common::observe,
    rational_compare_capacity::check_rational_compare_outputs,
    rational_compare_products::compare_rational_products};
use cosmos_foundation::{CancellationToken, Result};
use core::cmp::Ordering;

/// 精确三向比较真实规范有理数；正分母保证同正交叉积顺序，同负显式反序。
/// 入口取消优先；P/Q 的位许可和完整初始化长度都在任何写入/快捷成功前检查。
/// 活输入只读可别名，两产品互斥且不交输入。任何错误原样传播，不充当 Equal。
/// 异号/零 O(1)，同号非零 O(a*d+c*b+a+b+c+d)，a/b/c/d 依次为左分子/左分母/右分子/右分母字数。
/// 额外控制空间 O(1)，产品按两完整容量计；无申请、扩容、unsafe 或共享可写状态。
/// 返回 Ordering 不借任何参数，产品片可立即重借；确定结果后不以尾观察覆盖原错。
pub fn compare_rational(
    left: &RationalRef<'_, '_>, right: &RationalRef<'_, '_>,
    left_product: &mut [u32], right_product: &mut [u32],
    left_capacity: &NaturalCapacity, right_capacity: &NaturalCapacity,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let observed = observe(cancel);
    match observed { Ok(()) => (), Err(error) => return Err(error) }
    let left_preflight: &[u32] = left_product;
    let right_preflight: &[u32] = right_product;
    let checked = check_rational_compare_outputs(left, right, left_preflight, right_preflight, left_capacity, right_capacity);
    match checked { Ok(()) => (), Err(error) => return Err(error) }
    let left_numerator = left.numerator();
    let right_numerator = right.numerator();
    let left_sign = left_numerator.sign();
    let right_sign = right_numerator.sign();
    let signs = (left_sign, right_sign);
    let order = match signs {
        (IntegerSign::Negative, IntegerSign::Zero | IntegerSign::Positive) => Ordering::Less,
        (IntegerSign::Zero, IntegerSign::Negative) => Ordering::Greater,
        (IntegerSign::Zero, IntegerSign::Zero) => Ordering::Equal,
        (IntegerSign::Zero, IntegerSign::Positive) => Ordering::Less,
        (IntegerSign::Positive, IntegerSign::Negative | IntegerSign::Zero) => Ordering::Greater,
        (IntegerSign::Positive, IntegerSign::Positive) | (IntegerSign::Negative, IntegerSign::Negative) => {
            let left_magnitude = left_numerator.magnitude();
            let right_denominator = right.denominator();
            let right_magnitude = right_numerator.magnitude();
            let left_denominator = left.denominator();
            let left_work = &mut *left_product;
            let right_work = &mut *right_product;
            let compared = compare_rational_products(left_magnitude, right_denominator, right_magnitude, left_denominator,
                left_work, right_work, left_capacity, right_capacity, cancel);
            match compared {
                Err(error) => return Err(error),
                Ok(magnitude_order) => {
                    let negative = match left_sign { IntegerSign::Negative => true, IntegerSign::Zero | IntegerSign::Positive => false };
                    if negative {
                        match magnitude_order { Ordering::Less => Ordering::Greater, Ordering::Equal => Ordering::Equal, Ordering::Greater => Ordering::Less }
                    } else { magnitude_order }
                }
            }
        }
    };
    Ok(order)
}
