//! 两个同时存活的精确自然数交叉积及其顺序。
use crate::{NaturalCapacity, NaturalRef, compare_natural, mul_natural};
use cosmos_foundation::{CancellationToken, Result};
use core::cmp::Ordering;

/// 精确比较 |nL|×dR 与 |nR|×dL；调用者已经共同预检两完整输出。
/// 四输入可共享只读 backing，两输出互斥且不交活输入；第一积活到最终比较结束。
/// 任一乘法/比较失败立即原样退出，不消费半成品；返回标量不借输入或输出。
/// a/b/c/d 依次为左分子/左分母/右分子/右分母字数，时间 O(a*d+c*b+a+b+c+d)，额外控制 O(1)。
/// 不分配、扩容或转移 owner；取消沿真实乘法段和最终自然数比较传播，无共享可写状态。
pub(crate) fn compare_rational_products(
    left_numerator: &NaturalRef<'_>, right_denominator: &NaturalRef<'_>,
    right_numerator: &NaturalRef<'_>, left_denominator: &NaturalRef<'_>,
    left_product: &mut [u32], right_product: &mut [u32],
    left_capacity: &NaturalCapacity, right_capacity: &NaturalCapacity,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let left_work = &mut *left_product;
    let left_multiplied = mul_natural(left_numerator, right_denominator, left_work, left_capacity, cancel);
    let left_value = match left_multiplied { Ok(left_value) => left_value, Err(error) => return Err(error) };
    let right_work = &mut *right_product;
    let right_multiplied = mul_natural(right_numerator, left_denominator, right_work, right_capacity, cancel);
    let right_value = match right_multiplied { Ok(right_value) => right_value, Err(error) => return Err(error) };
    let left_value_ref = &left_value;
    let right_value_ref = &right_value;
    let compared = compare_natural(left_value_ref, right_value_ref, cancel);
    compared
}
