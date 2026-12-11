use super::original::Original;
use crate::{
    check::{
        ExactNumbers,
        input::{pack, ordered_source, unpack},
    },
    error::{observe, rejected, require},
};
use cosmos_foundation::Result;
use cosmos_intersection::{
    CanonicalCarrier, EventMerge, FragmentIntersectionPoint, PrimitiveFragment, RationalCircleInput, try_sort,
};
use core::cmp::Ordering::{Equal, Greater, Less};

/// @brief 从候选开边的来源记录回到原出现，核逐出现平铺及每载体开间互斥。
/// @pre 原始映射已独立验证，且 Incidences 已核对全部实际边端的载体从属。
/// @post 开边非零，使用真实载体及规范参考方向，来源无缺失、虚构或重复。
/// @complexity E 条边、J 个来源，O((E log(E+1)+J log(J+1)) L³) 时间和 O(E+J) 索引槽。
pub(super) fn verify(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    input: &Original<'_, '_, '_, '_, '_>,
    order: &mut [u64],
    claims: &mut [u64],
    numbers: &mut ExactNumbers<'_, '_>,
) -> Result<()> {
    let mut written = 0;
    for (i, slot) in order.iter_mut().enumerate() {
        observe(numbers.cancel)?;
        *slot = i as u64;
        let edge = events.edge(i).ok_or_else(rejected)?;
        let carrier: CanonicalCarrier<'_, '_, '_> = input.get(edge.carrier_source())?.into();
        let [a, b] = edge.endpoints();
        require(a != b && (!matches!(carrier, CanonicalCarrier::Line(_)) || a < b))?;
        let before = written;
        let mut sources = events.edge_sources(i).ok_or_else(rejected)?;
        while let Some((source, direction)) = sources.checked_next()? {
            observe(numbers.cancel)?;
            let claim = claims.get_mut(written).ok_or_else(rejected)?;
            let original = input.get(source)?;
            require(numbers.predicates.carriers(original.into(), carrier)? == Equal)?;
            require(direction == events.source(source).ok_or_else(rejected)?.direction())?;
            *claim = pack(source, i)?;
            written += 1;
        }
        require(written > before)?;
    }
    require(written == claims.len())?;
    verify_sources(events, input, claims, numbers)?;
    verify_carriers(events, input, order, numbers)
}

fn verify_sources(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    input: &Original<'_, '_, '_, '_, '_>,
    claims: &mut [u64],
    numbers: &mut ExactNumbers<'_, '_>,
) -> Result<()> {
    try_sort(claims, |&l, &r| {
        observe(numbers.cancel)?;
        let (left, le) = unpack(l);
        let (right, re) = unpack(r);
        if left != right {
            return Ok(left.cmp(&right));
        }
        let original = input.get(left)?;
        let ([start, _], _) = ordered_source(original, &mut numbers.predicates)?;
        let l = events.edge(le).ok_or_else(rejected)?.endpoints()[0];
        let r = events.edge(re).ok_or_else(rejected)?.endpoints()[0];
        let l = events.point(l).ok_or_else(rejected)?;
        let r = events.point(r).ok_or_else(rejected)?;
        after(&FragmentIntersectionPoint::Input(start), &l, &r, circle(original), numbers)
    })?;

    let mut pending = claims.iter().copied().map(unpack).peekable();
    for source in 0..input.len() {
        observe(numbers.cancel)?;
        let contour = events.source(source).ok_or_else(rejected)?;
        let [mut vertex, mut limit] = contour.endpoints();
        if contour.direction() == cosmos_intersection::SourceDirection::Reverse {
            core::mem::swap(&mut vertex, &mut limit);
        }
        let first = events.point(vertex).ok_or_else(rejected)?;
        let last = events.point(limit).ok_or_else(rejected)?;
        let carrier = circle(input.get(source)?);
        while let Some((_, edge)) = pending.next_if(|&(owner, _)| owner == source) {
            observe(numbers.cancel)?;
            let [lo, hi] = events.edge(edge).ok_or_else(rejected)?.endpoints();
            require(vertex == lo)?;
            let lo = events.point(lo).ok_or_else(rejected)?;
            let next = events.point(hi).ok_or_else(rejected)?;
            require(
                after(&first, &lo, &next, carrier, numbers)?
                    == Less,
            )?;
            require(after(&first, &next, &last, carrier, numbers)? != Greater)?;
            vertex = hi;
        }
        require(vertex == limit)?;
    }
    require(pending.next().is_none())
}

fn verify_carriers(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    input: &Original<'_, '_, '_, '_, '_>,
    order: &mut [u64],
    numbers: &mut ExactNumbers<'_, '_>,
) -> Result<()> {
    let edge = |id| events.edge(id).ok_or_else(rejected);
    try_sort(order, |&l, &r| {
        observe(numbers.cancel)?;
        let (l, r) = (edge(l as usize)?, edge(r as usize)?);
        let a = input.get(l.carrier_source())?;
        let b = input.get(r.carrier_source())?;
        let by_carrier = numbers.predicates.carriers(a.into(), b.into())?;
        if by_carrier != Equal {
            return Ok(by_carrier);
        }
        order_points(
            events,
            l.endpoints()[0],
            r.endpoints()[0],
            circle(a),
            numbers,
        )
    })?;
    let mut rows = order.iter().copied().map(|id| edge(id as usize));
    let Some(first) = rows.next().transpose()? else {
        return Ok(());
    };
    let mut start = first.endpoints();
    let mut previous = start;
    let mut carrier = input.get(first.carrier_source())?;
    for item in rows {
        observe(numbers.cancel)?;
        let next = item?;
        let other = input.get(next.carrier_source())?;
        if numbers.predicates.carriers(carrier.into(), other.into())? == Equal {
            let [lo, hi] = previous;
            require(order_points(events, lo, hi, circle(carrier), numbers)? == Less)?;
            require(
                order_points(events, hi, next.endpoints()[0], circle(carrier), numbers)? != Greater,
            )?;
        } else {
            verify_wrap(events, start, previous, circle(carrier), numbers)?;
            start = next.endpoints();
            carrier = other;
        }
        previous = next.endpoints();
    }
    verify_wrap(events, start, previous, circle(carrier), numbers)
}

fn verify_wrap(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    first: [usize; 2],
    last: [usize; 2],
    circle: Option<RationalCircleInput<'_, '_, '_>>,
    numbers: &mut ExactNumbers<'_, '_>,
) -> Result<()> {
    // 同圆只有该组末边可跨切口；回卷段必须止于首边之前或等于其起点。
    let [lo, hi] = last;
    if circle.is_some() && order_points(events, lo, hi, circle, numbers)? == Greater {
        require(order_points(events, hi, first[0], circle, numbers)? != Greater)?;
    }
    Ok(())
}

fn order_points(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    l: usize,
    r: usize,
    circle: Option<RationalCircleInput<'_, '_, '_>>,
    numbers: &mut ExactNumbers<'_, '_>,
) -> Result<core::cmp::Ordering> {
    let l = events.point(l).ok_or_else(rejected)?;
    let r = events.point(r).ok_or_else(rejected)?;
    match circle {
        Some(circle) => numbers.predicates.refined_circle_points(&l, &r, circle),
        None => numbers.predicates.refined_points(&l, &r),
    }
}

/// 同圆时将轴切口换成原正向起点。直线只比较字典序。
fn after(
    start: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
    left: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
    right: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
    circle: Option<RationalCircleInput<'_, '_, '_>>,
    numbers: &mut ExactNumbers<'_, '_>,
) -> Result<core::cmp::Ordering> {
    let Some(circle) = circle else { return numbers.predicates.refined_points(left, right); };
    numbers.predicates.refined_circle_after(start, left, right, circle)
}

fn circle<'a, 'n, 'd>(
    fragment: PrimitiveFragment<'a, 'n, 'd>,
) -> Option<RationalCircleInput<'a, 'n, 'd>> {
    match fragment {
        PrimitiveFragment::Arc { circle, .. } => Some(circle),
        _ => None,
    }
}
