//! 两个自然数交叉积的完整容量规划及共同写前预检。
use crate::{NaturalCapacity, RationalRef, natural_mul_capacity, mul_capacity::check_mul_output};
use cosmos_foundation::Result;

/// 规划 P=|左分子|×右分母、Q=|右分子|×左分母，返回次序固定为(P,Q)。
/// 两输入须由真实规范化形成，可共享只读 backing；不取得存储、不按符号省略规划。
/// 容量不借输入；自然数容量错误原样传播。时间/控制空间 O(1)，无共享可写状态。
pub fn rational_compare_capacity(left: &RationalRef<'_, '_>, right: &RationalRef<'_, '_>)
    -> Result<(NaturalCapacity, NaturalCapacity)>
{
    let left_numerator = left.numerator();
    let right_numerator = right.numerator();
    let left_magnitude = left_numerator.magnitude();
    let right_denominator = right.denominator();
    let right_magnitude = right_numerator.magnitude();
    let left_denominator = left.denominator();
    let left_planned = natural_mul_capacity(left_magnitude, right_denominator);
    let left_capacity = match left_planned { Ok(left_capacity) => left_capacity, Err(error) => return Err(error) };
    let right_planned = natural_mul_capacity(right_magnitude, left_denominator);
    let right_capacity = match right_planned { Ok(right_capacity) => right_capacity, Err(error) => return Err(error) };
    let assembled = (left_capacity, right_capacity);
    Ok(assembled)
}

/// 写前依次核 P/Q 的数学位许可及完整初始化长度，两次成功后才允许任一写入。
/// 零及异号快捷路径也必须通过本检查；错误原样保持，失败两片不变。
/// 只读长度，不访问 dirty 元素；O(1) 时间/空间，无分配或借用逃逸。
pub(crate) fn check_rational_compare_outputs(
    left: &RationalRef<'_, '_>, right: &RationalRef<'_, '_>,
    left_product: &[u32], right_product: &[u32],
    left_capacity: &NaturalCapacity, right_capacity: &NaturalCapacity,
) -> Result<()> {
    let left_numerator = left.numerator();
    let right_numerator = right.numerator();
    let left_magnitude = left_numerator.magnitude();
    let right_denominator = right.denominator();
    let right_magnitude = right_numerator.magnitude();
    let left_denominator = left.denominator();
    let left_checked = check_mul_output(left_magnitude, right_denominator, left_product, left_capacity);
    match left_checked { Ok(_) => (), Err(error) => return Err(error) }
    let right_checked = check_mul_output(right_magnitude, left_denominator, right_product, right_capacity);
    match right_checked { Ok(_) => (), Err(error) => return Err(error) }
    Ok(())
}
