use crate::{
    error::{observe, require},
    payload::{Payload, SupportEdge},
};
use cosmos_foundation::Result;
use cosmos_intersection::{CanonicalCarrier, try_sort};
use core::cmp::Ordering::{Equal, Greater, Less};
use super::Numbers;

/// @brief 检查精确全序、每载体的开间互斥及完整圆的两锚点。
/// @pre 来源检查已确认每条边非零、端点属于真实载体。
/// @post 每载体的边按区间顺序排列用于当前检查，完整圆左右锚点记入独占标志表。
/// @complexity V 个点、E 条边，O((V+E log(E+1)) L³) 时间及 O(V+E) 控制槽。
pub(super) fn verify(
    data: Payload<'_>,
    edges: &mut [u64],
    anchors: &mut [u64],
    numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    verify_order(data, numbers)?;
    for (index, slot) in edges.iter_mut().enumerate() {
        observe(numbers.cancel)?;
        *slot = index as u64;
    }
    try_sort(edges, |&l, &r| {
        observe(numbers.cancel)?;
        let l = data.edge(l as usize)?;
        let r = data.edge(r as usize)?;
        let lc = numbers.carrier(l.carrier)?;
        let rc = numbers.carrier(r.carrier)?;
        let carrier_order = numbers.predicates.carriers(lc.view(), rc.view())?;
        if carrier_order != Equal {
            return Ok(carrier_order);
        }
        numbers.points(data.point(l.endpoints[0])?, data.point(r.endpoints[0])?, lc.circle())
    })?;
    let mut groups = &*edges;
    while let Some((&first, remaining)) = groups.split_first() {
        observe(numbers.cancel)?;
        let edge = data.edge(first as usize)?;
        let carrier = numbers.carrier(edge.carrier)?;
        let mut len = 1;
        for &next in remaining {
            observe(numbers.cancel)?;
            let other = numbers.carrier(data.edge(next as usize)?.carrier)?;
            if numbers.predicates.carriers(carrier.view(), other.view())? != Equal {
                break;
            }
            len += 1;
        }
        let (group, remaining) = groups.split_at(len);
        verify_group(data, group, &edge, carrier.circle(), anchors, numbers)?;
        groups = remaining;
    }
    Ok(())
}

fn verify_order(data: Payload<'_>, numbers: &mut Numbers<'_, '_>) -> Result<()> {
    for i in 1..data.shape.points {
        observe(numbers.cancel)?;
        require(numbers.points(data.point(i - 1)?, data.point(i)?, None)? == Less)?;
    }
    for i in 1..data.shape.edges {
        observe(numbers.cancel)?;
        let l = data.edge(i - 1)?;
        let r = data.edge(i)?;
        let lc = numbers.carrier(l.carrier)?;
        let rc = numbers.carrier(r.carrier)?;
        let order = match (lc.view(), rc.view()) {
            (CanonicalCarrier::Line(_), CanonicalCarrier::Line(_)) => Equal,
            (l, r) => numbers.predicates.carriers(l, r)?,
        };
        require(order.then_with(|| l.endpoints.cmp(&r.endpoints)) == Less)?;
    }
    Ok(())
}

fn verify_group(
    data: Payload<'_>,
    edges: &[u64],
    first: &SupportEdge<'_>,
    circle: Option<cosmos_intersection::RationalCircleInput<'_, '_, '_>>,
    anchors: &mut [u64],
    numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    let first_start = data.point(first.endpoints[0])?;
    let mut latest_start = first_start;
    let mut latest_end = data.point(first.endpoints[1])?;
    let mut full = circle.is_some();
    // 只有排序末边可跨切口；其回卷部分还必须止于首边起点之前或该点本身。
    for &next in &edges[1..] {
        observe(numbers.cancel)?;
        let edge = data.edge(next as usize)?;
        let start = data.point(edge.endpoints[0])?;
        require(numbers.points(latest_end, latest_start, circle)? == Greater)?;
        let adjoining = numbers.points(latest_end, start, circle)?;
        require(adjoining != Greater)?;
        full &= adjoining == Equal;
        latest_start = start;
        latest_end = data.point(edge.endpoints[1])?;
    }
    if let Some(circle) = circle {
        let first_order = numbers.points(latest_end, first_start, Some(circle))?;
        if numbers.points(latest_end, latest_start, Some(circle))? == Less {
            require(first_order != Greater)?;
        }
        full &= first_order == Equal;
        if full {
            verify_anchors(data, edges, circle, anchors, numbers)?;
        }
    }
    Ok(())
}

fn verify_anchors(
    data: Payload<'_>,
    edges: &[u64],
    circle: cosmos_intersection::RationalCircleInput<'_, '_, '_>,
    anchors: &mut [u64],
    numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    let mut sides = [false; 2];
    // 全圆各开间首尾相邻。每个存在的圆上边端在某条边的起点出现。
    for &index in edges {
        observe(numbers.cancel)?;
        let rank = data.edge(index as usize)?.endpoints[0];
        if let Some(side) = numbers.extreme(data.point(rank)?, circle)? {
            require(side != Equal)?;
            sides[usize::from(side == Greater)] = true;
            anchors[rank] = 1;
        }
    }
    require(sides == [true; 2])
}
