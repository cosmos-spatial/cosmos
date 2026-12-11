//! 从单位切口 1 起沿指定方向的真实全序。

use super::{
    complex_table::{AlgebraWork, ComplexTable},
    invariant,
};
use crate::ArcDirection;
use cosmos_foundation::Result;
use cosmos_numeric::{RadicalTable, RationalRef};
use core::cmp::Ordering;

/// @pre 两值为单位相位。切口归于第一半平面，对拓点归于第二半平面。
/// @return 相关根式下也用真实半平面符号和叉积裁决，不以系数列表相等代替。
pub(super) fn compare(
    left: &ComplexTable<'_>,
    right: &ComplexTable<'_>,
    direction: ArcDirection,
    roots: &[&RationalRef<'_, '_>],
    cross: &mut RadicalTable<'_>,
    scratch: &mut AlgebraWork<'_, '_, '_>,
) -> Result<Ordering> {
    let clockwise = matches!(direction, ArcDirection::Clockwise);
    let half_left = second_half(left, clockwise, roots, scratch)?;
    let half_right = second_half(right, clockwise, roots, scratch)?;
    let halves = half_left.cmp(&half_right);
    if halves != Ordering::Equal {
        return Ok(halves);
    }
    cross.pair_products(
        [(&left.re, &right.im), (&left.im, &right.re)],
        true,
        roots,
        scratch.products,
        &mut scratch.ops,
    )?;
    let order = scratch.sign(cross, roots)?;
    Ok(if clockwise { order } else { order.reverse() })
}

fn second_half(
    value: &ComplexTable<'_>,
    clockwise: bool,
    roots: &[&RationalRef<'_, '_>],
    scratch: &mut AlgebraWork<'_, '_, '_>,
) -> Result<bool> {
    let y = scratch.sign(&value.im, roots)?;
    if y != Ordering::Equal {
        return Ok((y == Ordering::Less) != clockwise);
    }
    match scratch.sign(&value.re, roots)? {
        Ordering::Less => Ok(true),
        Ordering::Greater => Ok(false),
        Ordering::Equal => Err(invariant()),
    }
}
