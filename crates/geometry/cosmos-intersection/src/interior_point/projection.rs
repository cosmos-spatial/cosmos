use core::cmp::Ordering;

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{QuadraticRef, RationalRef, RationalSlot, strict_rational_separator};

use crate::{
    ArcDirection, PointInput, RationalCircleInput,
    endpoint_check::common_domain, event_merge::compare::Comparison, fragment_interval::{ArcInterval, view},
    horizontal_extrema, overlap_preflight::{endpoint_fits, invalid, observe}, segment_order::scalar,
};

use super::{InteriorPointCapacity, capacity::overflow};

pub(super) fn separate<'o, 'a, 'n, 'd>(
    [a, b]: [&'a QuadraticRef<'a, 'n, 'd>; 2], is_x: bool, forbidden: &[PointInput<'a, 'n, 'd>],
    output: RationalSlot<'o>, work: &mut [u32], capacity: &InteriorPointCapacity, cancel: CancellationToken<'_>,
) -> Result<RationalRef<'o, 'o>> {
    let compare = &capacity.projection;
    let (lo, mut hi) = match scalar(a, b, work, compare, cancel)? {
        Ordering::Less => (a, b),
        Ordering::Greater => (b, a),
        Ordering::Equal => return Err(invalid()),
    };
    // 只保留严格位于 lo 之上的最小投影。端点投影、重复及片外值都无须排序。
    // 每个原始禁点先核坐标域，因此宽区间的外点也不能隐藏非法二次组合。
    for &point in forbidden {
        observe(cancel)?;
        if !endpoint_fits(point, capacity.input_bits) { return Err(overflow()); }
        if !common_domain(point, work, compare, cancel)? {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        let projected = if is_x { point.x } else { point.y };
        if scalar(lo, projected, work, compare, cancel)? == Ordering::Less
            && scalar(projected, hi, work, compare, cancel)? == Ordering::Less
        {
            hi = projected;
        }
    }
    strict_rational_separator(lo, hi, output, work, &capacity.separator, cancel)
}

pub(super) fn arc<'o>(
    endpoints: [PointInput<'_, '_, '_>; 2], circle: RationalCircleInput<'_, '_, '_>, direction: ArcDirection,
    forbidden: &[PointInput<'_, '_, '_>], output: RationalSlot<'o>, extreme: &mut [u32],
    work: &mut [u32], capacity: &InteriorPointCapacity, cancel: CancellationToken<'_>,
) -> Result<(RationalRef<'o, 'o>, bool)> {
    let compare = &capacity.projection;
    let [start, end] = endpoints;
    let clockwise = matches!(direction, ArcDirection::Clockwise);
    let ascending = match scalar(start.y, &QuadraticRef::rational(circle.k), work, compare, cancel)? {
        Ordering::Greater => clockwise,
        Ordering::Less => !clockwise,
        Ordering::Equal => scalar(start.x, &QuadraticRef::rational(circle.h), work, compare, cancel)? == Ordering::Less,
    };
    // 当前半圆沿遍历方向的第一个极值由 x 增减确定。若其不在原弧上，则原末端
    // 位于该单调片，弧的起点恰在极值时也不会选择起点自身。
    let storage = if ascending { [None, Some(extreme)] } else { [Some(extreme), None] };
    let mut cmp = Comparison { workspace: work, capacity: compare, cancel };
    let [left, right] = horizontal_extrema::construct(circle, storage, capacity.extreme_words, &mut cmp)?;
    let extremum = left.or(right).ok_or_else(invalid)?;
    let x = view(extremum.x(), work, compare, cancel)?;
    let y = view(extremum.y(), work, compare, cancel)?;
    let extreme = PointInput { x: &x, y: &y };
    let interval = ArcInterval::new(endpoints, circle, direction, work, compare, cancel)?;
    let boundary = if interval.contains(extreme, work, compare, cancel)? { extreme.x } else { end.x };
    let projection = separate([start.x, boundary], true, forbidden, output, work, capacity, cancel)?;
    // tau = -sigma * sign(xV-xU)，逆时针弧在横坐标递增段位于圆心下侧。
    Ok((projection, clockwise == ascending))
}
