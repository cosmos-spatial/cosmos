use super::{CheckedConvexSum, Payload, Vertex, gcd};
use crate::{
    PublishedRegionEdge, PublishedRegionGeometry, RegionPoint, RegionRational,
    error::{observe, rejected, require},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::IntegerSign;
use cosmos_region_boundary::RegionComponentKind::{Exterior, Interior};
use core::mem::size_of;

/// @brief 不借 Producer 的排序和逆映射，从冻结游走恢复真实源循环并验证规范目录。
/// @note 一块严格凸环的每条原几何边唯一。实际规范载线满足端点方程并为有符号互素整数，
/// 因而独立核出全部几何键。实际回读的后继、两侧和分量成员完整对应这一简单闭环。
pub(super) fn verify(
    source: &CheckedConvexSum<'_>,
    data: &Payload<'_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let ring = source.vertices();
    let n = ring.len();
    require(
        n >= 3
            && data.shape.points == n
            && data.shape.edges == n
            && data.shape.walks == 1
            && data.shape.components == 2,
    )?;
    data.verify_directory()?;
    let mut previous = None;
    for id in 0..n {
        observe(cancel)?;
        let point = point(data.point(id)?)?;
        require(previous.is_none_or(|before| before < point))?;
        previous = Some(point);
    }
    let exterior = data.component(0)?;
    let interior = data.component(1)?;
    require(
        exterior.kind == Exterior
            && exterior.member_count() == n
            && interior.kind == Interior
            && interior.member_count() == 1
            && interior.member(0) == Some(0),
    )?;
    let mut key = None;
    for id in 0..n {
        observe(cancel)?;
        let edge = data.edge(id)?;
        let line = valid_line(data, &edge)?;
        let current = (line, edge.endpoints);
        require(key.is_none_or(|before| before < current) && exterior.member(id) == Some(id))?;
        require(edge.walk == 0 && edge.left_component == 1 && edge.right_component == 0)?;
        key = Some(current);
    }
    let walk = data.walk(0)?;
    require(walk.left_component == 1 && walk.edge_count() == n && walk.edge(0) == Some(0))?;
    let first = point(data.point(data.edge(0)?.endpoints[0])?)?;
    let mut start = None;
    for (i, &p) in ring.iter().enumerate() {
        observe(cancel)?;
        if p == first {
            start = Some(i);
            break;
        }
    }
    let start = start.ok_or_else(rejected)?;
    for pos in 0..n {
        observe(cancel)?;
        let edge = data.edge(walk.edge(pos).ok_or_else(rejected)?)?;
        let [a, b] = edge.endpoints;
        let expected = [ring[(start + pos) % n], ring[(start + pos + 1) % n]];
        require(
            [point(data.point(a)?)?, point(data.point(b)?)?] == expected
                && walk.edge((pos + 1) % n) == Some(edge.successor),
        )?;
    }
    Ok(())
}

fn valid_line(data: &Payload<'_>, edge: &PublishedRegionEdge<'_>) -> Result<[i64; 3]> {
    let PublishedRegionGeometry::Segment { a, b, c } = edge.geometry else {
        return Err(rejected());
    };
    let [a, b, c] = [integer(a)?, integer(b)?, integer(c)?];
    require((a, b) > (0, 0) && gcd(a.unsigned_abs(), b.unsigned_abs()) == 1)?;
    for id in edge.endpoints {
        let [x, y] = point(data.point(id)?)?;
        require(
            i128::from(a) * i128::from(x) + i128::from(b) * i128::from(y) + i128::from(c) == 0,
        )?;
    }
    Ok([a, b, c])
}

fn point(RegionPoint([x, y]): RegionPoint<'_>) -> Result<Vertex> {
    require(x.radical().is_none() && y.radical().is_none())?;
    let point = [integer(x.center())?, integer(y.center())?];
    require(
        point
            .iter()
            .all(|value| value.unsigned_abs() <= 2_000_000_000),
    )?;
    Ok(point)
}

fn integer(q: RegionRational<'_>) -> Result<i64> {
    require(q.denominator_limbs() == [1])?;
    let words = q.numerator_limbs();
    let sign = q.sign();
    if matches!(sign, IntegerSign::Zero) {
        require(words.is_empty())?;
        return Ok(0);
    }
    require(words.len() <= 2 && words.last().is_some_and(|&high| high != 0))?;
    let magnitude = words
        .iter()
        .rev()
        .fold(0i128, |m, &limb| (m << 32) + i128::from(limb));
    let signed = if matches!(sign, IntegerSign::Negative) {
        -magnitude
    } else {
        magnitude
    };
    i64::try_from(signed).map_err(|_| rejected())
}

pub(super) fn control_bytes() -> u64 {
    size_of::<(
        [PublishedRegionEdge<'_>; 5],
        [RegionPoint<'_>; 6],
        [RegionRational<'_>; 7],
        [Option<([i64; 3], [usize; 2])>; 3],
        [i128; 9],
        [usize; 24],
        [CancellationToken<'_>; 5],
    )>() as u64
}
