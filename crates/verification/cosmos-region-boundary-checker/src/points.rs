use crate::{error::{observe, rejected, require}, source::{Material, Skeleton, Source, UNSET, carrier, index, slot}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{CanonicalCarrier, MaterialMember::{Inside, Outside}, SupportPredicates, try_sort};
use core::cmp::Ordering::{Equal, Greater, Less};

const REQUIRED: u64 = 1;
pub(super) const PRESENT: u64 = 2;

/// 解析开边互不重叠。同载体且相反参考方向的两支才可在顶点消去，
/// 辅助边及与结果无关的孤立点不计入。遍历全部已检出边环，耗时 O(V+H) 次读取和 O(V) 次比较。
pub(super) fn mark_branches(
    material: &Material<'_>,
    marks: &mut [u64],
    predicates: &mut SupportPredicates<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let skeleton = material.faces().components();
    for (vertex, mark) in marks.iter_mut().enumerate() {
        observe(cancel)?;
        let mut branches = [0; 2];
        let mut count = 0;
        for half in skeleton.outgoing(vertex).ok_or_else(rejected)? {
            observe(cancel)?;
            if matches!(material.half_edge_members(half), Some([Inside, Outside] | [Outside, Inside])) {
                if let Some(entry) = branches.get_mut(count) {
                    *entry = half;
                }
                count += 1;
            }
        }
        *mark = match count {
            0 => 0,
            2 => {
                let a = skeleton.half_edge(branches[0]).ok_or_else(rejected)?;
                let b = skeleton.half_edge(branches[1]).ok_or_else(rejected)?;
                u64::from(a.direction == b.direction
                    || predicates.carriers(carrier(skeleton, &a)?, carrier(skeleton, &b)?)? != Equal)
            }
            _ => REQUIRED,
        };
    }
    Ok(())
}

/// 以真实载体和逆时针起点排序全部选中圆区间。已检子弧沿参考正向单周前进，
/// 且开区间不重叠。每个端点若精确接到周序下一段的起点（含尾接首），则无圆周空隙。
/// 周序与真实游走及其方向无关。A 条选中圆子弧需要 O(A log(A+1)) 次精确比较。
pub(super) fn mark_circle_anchors(
    skeleton: &Skeleton<'_>,
    next: &[u64],
    order: &mut [u64],
    marks: &mut [u64],
    predicates: &mut SupportPredicates<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut count = 0;
    for (edge, &successor) in next.iter().enumerate() {
        observe(cancel)?;
        if successor != UNSET {
            let half = 2 * edge;
            let interval = skeleton.half_edge(half).ok_or_else(rejected)?;
            if matches!(carrier(skeleton, &interval)?, CanonicalCarrier::Circle(_)) {
                order[count] = slot(half)?;
                count += 1;
            }
        }
    }
    let order = &mut order[..count];
    try_sort(order, |&a, &b| {
        observe(cancel)?;
        let lhs = skeleton.half_edge(index(a)?).ok_or_else(rejected)?;
        let rhs = skeleton.half_edge(index(b)?).ok_or_else(rejected)?;
        let circle = carrier(skeleton, &lhs)?;
        let order = predicates.carriers(circle, carrier(skeleton, &rhs)?)?;
        if order != Equal {
            return Ok(order);
        }
        let CanonicalCarrier::Circle(circle) = circle else { return Err(rejected()) };
        predicates.refined_circle_points(
            &skeleton.point(lhs.endpoints[0]).ok_or_else(rejected)?,
            &skeleton.point(rhs.endpoints[0]).ok_or_else(rejected)?,
            circle,
        )
    })?;

    let mut first = 0;
    while let Some(&half) = order.get(first) {
        observe(cancel)?;
        let start = skeleton.half_edge(index(half)?).ok_or_else(rejected)?;
        let CanonicalCarrier::Circle(circle) = carrier(skeleton, &start)? else { return Err(rejected()) };
        let mut end = first + 1;
        let mut last_vertex = start.endpoints[1];
        let mut continuous = true;
        while let Some(&half) = order.get(end) {
            observe(cancel)?;
            let segment = skeleton.half_edge(index(half)?).ok_or_else(rejected)?;
            if predicates.carriers(CanonicalCarrier::Circle(circle), carrier(skeleton, &segment)?)? != Equal {
                break;
            }
            continuous &= last_vertex == segment.endpoints[0];
            last_vertex = segment.endpoints[1];
            end += 1;
        }
        if continuous && last_vertex == start.endpoints[0] {
            let mut found = [false; 2];
            for &half in &order[first..end] {
                observe(cancel)?;
                let vertex = skeleton.half_edge(index(half)?).ok_or_else(rejected)?.endpoints[0];
                let point = skeleton.point(vertex).ok_or_else(rejected)?;
                let slot = match predicates.refined_horizontal_extreme(&point, circle)? {
                    Some(Less) => 0,
                    Some(Greater) => 1,
                    None => continue,
                    Some(Equal) => return Err(rejected()),
                };
                require(!found[slot])?;
                found[slot] = true;
                marks[vertex] = REQUIRED;
            }
            require(found == [true; 2])?;
        }
        first = end;
    }
    Ok(())
}

/// 与完整必留点集建立双射，并核对实际稳定读值和字典序。时间 O(V+P L³)，P 为候选点数。
pub(super) fn verify_points(
    source: &Source<'_, '_, '_>,
    marks: &mut [u64],
    predicates: &mut SupportPredicates<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut previous = None;
    let skeleton = source.material.faces().components();
    for stable in 0..source.candidate.point_count() {
        observe(cancel)?;
        let point = source.candidate.source_point(stable).ok_or_else(rejected)?;
        let vertex = source.partition.source_vertex(point).ok_or_else(rejected)?;
        let mark = marks.get_mut(vertex).ok_or_else(rejected)?;
        require(*mark == REQUIRED)?;
        *mark = PRESENT;
        let actual = source.candidate.point(stable).ok_or_else(rejected)?;
        let exact = skeleton.point(vertex).ok_or_else(rejected)?;
        require(predicates.refined_points(&actual, &exact)? == Equal)?;
        if let Some(previous) = previous {
            require(predicates.refined_points(&previous, &actual)? == Less)?;
        }
        previous = Some(actual);
    }
    for &mark in marks.iter() {
        observe(cancel)?;
        require(mark != REQUIRED)?;
    }
    Ok(())
}
