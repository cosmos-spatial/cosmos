use super::{DISK_SHAPE, Disk, MAX_TWICE_RADIUS, Payload};
use crate::{PublishedRegionEdge, PublishedRegionGeometry, RegionPoint, RegionRational, error::observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ArcDirection;
use cosmos_numeric::IntegerSign;
use cosmos_region_boundary::RegionComponentKind;
use core::mem::size_of;

/// 核实实际冻结记录的全部拓扑、载体、规范幅值和相反锚点。共载体的两个完整逆时针
/// 半圆沿同一游走使唯一有界分量恒在左侧，由此识别的闭集恰为所读圆盘。
pub(super) fn disk(payload: &Payload<'_>, cancel: CancellationToken<'_>) -> Result<Option<Disk>> {
    observe(cancel)?;
    let shape = payload.shape;
    if (shape.points, shape.edges, shape.walks, shape.components, shape.records)
        != (DISK_SHAPE.points, DISK_SHAPE.edges, DISK_SHAPE.walks, DISK_SHAPE.components, DISK_SHAPE.records)
    {
        return Ok(None);
    }
    payload.verify_directory()?;
    let walk = payload.walk(0)?;
    let outside = payload.component(0)?;
    let inside = payload.component(1)?;
    if walk.left_component != 1 || walk.edges != [0, 1]
        || !matches!(outside.kind, RegionComponentKind::Exterior) || outside.members != [0, 1]
        || !matches!(inside.kind, RegionComponentKind::Interior) || inside.members != [0]
    {
        return Ok(None);
    }
    let Some(west) = doubled(payload.point(0)?) else { return Ok(None); };
    let Some(east) = doubled(payload.point(1)?) else { return Ok(None); };
    let Some(first) = circle(payload.edge(0)?, 0) else { return Ok(None); };
    observe(cancel)?;
    let Some(second) = circle(payload.edge(1)?, 1) else { return Ok(None); };
    Ok(if first == second { bound_disk(first, west, east) } else { None })
}

fn bound_disk([h, k, r2]: [Ratio; 3], west: [i128; 2], east: [i128; 2]) -> Option<Disk> {
    let in_p0 = |Ratio { n, d }| d == 1 && (-1_000_000_000..=1_000_000_000).contains(&n);
    if !in_p0(h) || !in_p0(k) { return None; }
    let dx = east[0] - west[0];
    if dx <= 0 || dx % 2 != 0 { return None; }
    let d = dx / 2;
    if d > i128::from(MAX_TWICE_RADIUS)
        || west != [2 * h.n - d, 2 * k.n]
        || east != [2 * h.n + d, 2 * k.n]
        || r2.n * 4 != r2.d * d * d
    {
        return None;
    }
    Some(Disk { center: [h.n as i32, k.n as i32], twice_radius: d as u64 })
}

fn doubled(RegionPoint([x, y]): RegionPoint<'_>) -> Option<[i128; 2]> {
    let scalar = |value: crate::publication::RegionCoordinate<'_>| {
        let Ratio { n, d } = ratio(value.center())?;
        (value.radical().is_none() && d <= 2).then_some(n * 2 / d)
    };
    Some([scalar(x)?, scalar(y)?])
}

fn circle(edge: PublishedRegionEdge<'_>, start: usize) -> Option<[Ratio; 3]> {
    if (edge.endpoints, edge.walk, edge.successor, edge.left_component, edge.right_component)
        != ([start, 1 - start], 0, 1 - start, 1, 0)
    {
        return None;
    }
    let PublishedRegionGeometry::Arc { h, k, radius_squared, direction: ArcDirection::Counterclockwise }
        = edge.geometry else { return None; };
    Some([ratio(h)?, ratio(k)?, ratio(radius_squared)?])
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Ratio {
    n: i128,
    d: i128,
}

fn ratio(q: RegionRational<'_>) -> Option<Ratio> {
    let numerator = q.numerator_limbs();
    let &[d @ (1 | 2 | 4)] = q.denominator_limbs() else { return None; };
    let sign = match q.sign() {
        IntegerSign::Zero if numerator.is_empty() && d == 1 => return Some(Ratio { n: 0, d: 1 }),
        IntegerSign::Zero => return None,
        IntegerSign::Positive => 1,
        IntegerSign::Negative => -1,
    };
    if numerator.is_empty() || numerator.len() > 3 || numerator.last() == Some(&0)
        || (d != 1 && numerator[0] % 2 == 0)
    {
        return None;
    }
    // 至多 96 位候选幅值。在比较平方之前先核实实际两倍半径的 33 位上界。
    let magnitude = numerator.iter().rev().fold(0i128, |high, &word| (high << 32) | i128::from(word));
    Some(Ratio { n: sign * magnitude, d: i128::from(d) })
}

pub(super) fn control_bytes() -> u64 {
    use crate::publication::{PublishedRegionComponent, PublishedRegionWalk, RegionCoordinate};
    size_of::<([Payload<'_>; 3], [PublishedRegionWalk<'_>; 2], [PublishedRegionComponent<'_>; 4],
        [PublishedRegionEdge<'_>; 3], [RegionPoint<'_>; 3], [RegionCoordinate<'_>; 4],
        [RegionRational<'_>; 6], [Ratio; 15], [i128; 18], [CancellationToken<'_>; 6])>() as u64
}
