use super::super::line_projection::scalar::{Numbers, Value};
use cosmos_foundation::Result;
use core::cmp::Ordering::{self, Equal, Less, Greater};

/// 同一真实圆上，以正横轴为零、逆时针比较。将圆分成互斥半圆后，
/// 横坐标在各半圆上严格单调，故无需叉乘两点可能不同的二次根基。
/// O(1) 次精确实数比较，幅值受同一工作区管理。
pub(super) fn compare(
    p: [Value<'_>; 2], q: [Value<'_>; 2], center: [Value<'_>; 2], numbers: &mut Numbers<'_, '_>,
) -> Result<Ordering> {
    let half = |[x, y]: [Value<'_>; 2], numbers: &mut Numbers<'_, '_>| -> Result<bool> {
        Ok(match numbers.cmp(y, center[1])? {
            Less => true,
            Greater => false,
            Equal => numbers.cmp(x, center[0])? == Less,
        })
    };
    let left = half(p, numbers)?;
    let right = half(q, numbers)?;
    if left != right { return Ok(left.cmp(&right)); }
    let order = numbers.cmp(p[0], q[0])?;
    Ok(if left { order } else { order.reverse() })
}

/// 同一真实圆上的闭逆时针区间，跨零时合并轴的两侧。
pub(super) fn contains(
    [a, b]: [[Value<'_>; 2]; 2], point: [Value<'_>; 2], center: [Value<'_>; 2],
    numbers: &mut Numbers<'_, '_>,
) -> Result<bool> {
    let ab = compare(a, b, center, numbers)?;
    let after_a = compare(point, a, center, numbers)? != Less;
    let before_b = compare(point, b, center, numbers)? != Greater;
    Ok(if ab == Less { after_a && before_b } else { after_a || before_b })
}
