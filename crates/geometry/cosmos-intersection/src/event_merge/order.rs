use super::{
    carrier::compare_carriers,
    compare::Comparison,
    input::{ContourInput, is_arc},
    point::EventPointSlot,
    sort::try_sort,
    storage::{EventCutSlot, EventSource},
};
use crate::{
    PrimitiveFragment, RationalCircleInput,
    overlap_preflight::{invalid, observe},
};
use cosmos_foundation::Result;
use core::cmp::Ordering;

pub(super) fn fragment<'a, 'n, 'd>(
    contours: &[ContourInput<'a, 'n, 'd>],
    source: &EventSource,
) -> PrimitiveFragment<'a, 'n, 'd> {
    contours[source.contour].fragments[source.fragment]
}

/// 排序用原始编号打破精确同键的平局，从而载体代表固定为最早的同载体来源。
pub(super) fn group_carriers(
    contours: &[ContourInput<'_, '_, '_>],
    sources: &mut [EventSource],
    order: &mut [usize],
    cmp: &mut Comparison<'_, '_>,
) -> Result<()> {
    fill_indices(order, cmp)?;
    try_sort(order, |left, right| {
        observe(cmp.cancel)?;
        let order = compare_carriers(
            fragment(contours, &sources[*left]),
            fragment(contours, &sources[*right]),
            cmp,
        )?;
        Ok(order.then_with(|| left.cmp(right)))
    })?;

    if let Some((&first, rest)) = order.split_first() {
        let mut carrier = first;
        sources[first].carrier = first;
        for &source in rest {
            observe(cmp.cancel)?;
            if compare_carriers(
                fragment(contours, &sources[carrier]),
                fragment(contours, &sources[source]),
                cmp,
            )? != Ordering::Equal
            {
                carrier = source;
            }
            sources[source].carrier = carrier;
        }
    }
    Ok(())
}

/// 点按全局精确字典序归组，原始端点优先作为同点的只读代表。
pub(super) fn rank_points(
    points: &mut [EventPointSlot<'_, '_, '_, '_>],
    order: &mut [usize],
    cmp: &mut Comparison<'_, '_>,
) -> Result<usize> {
    fill_indices(order, cmp)?;
    try_sort(order, |left, right| {
        let order = compare_points(points, *left, *right, None, cmp)?;
        Ok(order.then_with(|| left.cmp(right)))
    })?;

    let mut nodes = 0;
    for index in 0..order.len() {
        observe(cmp.cancel)?;
        let raw = order[index];
        if nodes == 0
            || compare_points(points, order[nodes - 1], raw, None, cmp)? != Ordering::Equal
        {
            order[nodes] = raw;
            nodes += 1;
        }
        points[raw].node = nodes - 1;
    }
    Ok(nodes)
}

/// 同载体同点仅保留一条切分记录，但同秩的每个原端点都逐一绑定。
/// 直线可使用全局字典序秩；圆的周序须在本载体上重新计算。
pub(super) fn rank_cuts(
    contours: &[ContourInput<'_, '_, '_>],
    sources: &mut [EventSource],
    points: &[EventPointSlot<'_, '_, '_, '_>],
    cuts: &mut [EventCutSlot],
    cmp: &mut Comparison<'_, '_>,
) -> Result<usize> {
    try_sort(cuts, |left, right| {
        observe(cmp.cancel)?;
        let carrier_order = left.carrier.cmp(&right.carrier);
        if carrier_order != Ordering::Equal {
            return Ok(carrier_order);
        }
        let ln = points[left.point].node;
        let rn = points[right.point].node;
        if ln == rn {
            return Ok(Ordering::Equal);
        }
        match fragment(contours, &sources[left.carrier]) {
            PrimitiveFragment::Segment { .. } => Ok(ln.cmp(&rn)),
            PrimitiveFragment::Arc { circle, .. } => {
                compare_points(points, left.point, right.point, Some(circle), cmp)
            }
        }
    })?;

    let mut count = 0;
    for i in 0..cuts.len() {
        observe(cmp.cancel)?;
        let mut cut = cuts[i];
        let raw = cut.point;
        cut.point = points[raw].node;
        if count == 0
            || (cuts[count - 1].carrier, cuts[count - 1].point) != (cut.carrier, cut.point)
        {
            cuts[count] = cut;
            count += 1;
        }
        if let Some(source) = sources.get_mut(raw / 2) {
            source.cuts[raw % 2] = count - 1;
        }
    }

    let mut first = 0;
    for i in 0..count {
        observe(cmp.cancel)?;
        let carrier = cuts[i].carrier;
        if i + 1 < count && cuts[i + 1].carrier == carrier {
            cuts[i].next = Some(i + 1);
        } else {
            cuts[i].next = is_arc(fragment(contours, &sources[carrier])).then_some(first);
            first = i + 1;
        }
    }
    Ok(count)
}

fn fill_indices(order: &mut [usize], cmp: &Comparison<'_, '_>) -> Result<()> {
    for (idx, value) in order.iter_mut().enumerate() {
        observe(cmp.cancel)?;
        *value = idx;
    }
    Ok(())
}

fn compare_points(
    points: &[EventPointSlot<'_, '_, '_, '_>],
    left: usize,
    right: usize,
    circle: Option<RationalCircleInput<'_, '_, '_>>,
    cmp: &mut Comparison<'_, '_>,
) -> Result<Ordering> {
    cmp.points(
        points[left].geometry().ok_or_else(invalid)?,
        points[right].geometry().ok_or_else(invalid)?,
        circle,
    )
}
