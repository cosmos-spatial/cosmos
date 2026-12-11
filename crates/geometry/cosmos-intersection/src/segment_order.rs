//! 合法同载体点的字典序与从右极值开始的逆时针圆周序。
use crate::{PointInput, segment_workspace::comparison};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{QuadraticComparisonCapacity, QuadraticRef, RadicalRef, RationalRef, compare_quadratic, compare_radical};
use core::cmp::Ordering;

pub(crate) fn scalar(
    left: &QuadraticRef<'_, '_, '_>,
    right: &QuadraticRef<'_, '_, '_>,
    buffer: &mut [u32],
    capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    compare_quadratic(left, right, comparison(buffer, capacity), capacity, cancel)
}

/// 同直线点按 (x,y) 字典序；允许跨二次域，垂线自然使用 y。
/// 固定至多两次精确比较，时间 O(L³)、工作 O(L) 位；失败不变为相等。
pub(crate) fn lexical(
    left: PointInput<'_, '_, '_>,
    right: PointInput<'_, '_, '_>,
    buffer: &mut [u32],
    capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let x = scalar(left.x, right.x, buffer, capacity, cancel)?;
    if x == Ordering::Equal {
        scalar(left.y, right.y, buffer, capacity, cancel)
    } else {
        Ok(x)
    }
}

/// 已关联同一正半径圆的点按规范 01 §4.13 的逆时针全序比较。
/// 上半圆内部及右极值为第一组，x 递减；下半圆及左极值为第二组，x 递增。
/// 无极角、叉积或近似，固定次比较；O(L³) 时间/O(L) 独占工作，原错误传回。
pub(crate) fn circular(
    left: PointInput<'_, '_, '_>,
    right: PointInput<'_, '_, '_>,
    h: &RationalRef<'_, '_>,
    k: &RationalRef<'_, '_>,
    buffer: &mut [u32],
    capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    circular_radicals([left.x.into(), left.y.into()], [right.x.into(), right.y.into()], h, k, buffer, capacity, cancel)
}

/// 与二次点圆周序共用判据，只借精确坐标分量。前件是两个点均已关联该圆。
pub(crate) fn circular_radicals(
    left: [RadicalRef<'_, '_, '_>; 2], right: [RadicalRef<'_, '_, '_>; 2],
    h: &RationalRef<'_, '_>, k: &RationalRef<'_, '_>, buffer: &mut [u32],
    capacity: &QuadraticComparisonCapacity, cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let left_first = in_upper_or_right(left, h, k, buffer, capacity, cancel)?;
    let right_first = in_upper_or_right(right, h, k, buffer, capacity, cancel)?;
    if left_first != right_first {
        return Ok(if left_first {
            Ordering::Less
        } else {
            Ordering::Greater
        });
    }
    let x = compare_radical(left[0], right[0], comparison(buffer, capacity), capacity, cancel)?;
    Ok(if left_first { x.reverse() } else { x })
}

fn in_upper_or_right(
    [x, y]: [RadicalRef<'_, '_, '_>; 2],
    h: &RationalRef<'_, '_>,
    k: &RationalRef<'_, '_>,
    buffer: &mut [u32],
    capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    match compare_radical(y, (&QuadraticRef::rational(k)).into(), comparison(buffer, capacity), capacity, cancel)? {
        Ordering::Greater => Ok(true),
        Ordering::Less => Ok(false),
        Ordering::Equal => match compare_radical(x, (&QuadraticRef::rational(h)).into(), comparison(buffer, capacity), capacity, cancel)?
        {
            Ordering::Greater => Ok(true),
            Ordering::Less => Ok(false),
            Ordering::Equal => Err(Error::new(ErrorCode::InternalInvariantViolation)),
        },
    }
}
