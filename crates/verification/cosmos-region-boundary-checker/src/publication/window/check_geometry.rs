//! 独立几何判据按真实有向载体核对窗口和冻结交点。

use super::super::source::{Bounds, Edge, Source, algebraic_eq, line as coefficients, narrow, parts, radius_squared, rational_eq};
use crate::{PublishedRegion, PublishedRegionGeometry::{self, Arc, Segment}, RegionCoordinate, RegionRational,
    error::{observe, rejected, require}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ArcDirection::{Clockwise, Counterclockwise};
use cosmos_numeric::QuadraticBranch::{Negative, Positive};
use cosmos_region_boundary::window_clip::ClipRational as Q;

/// 四个不同精确顶点和四条轴向线段构成实矩形。下边的已检材料在前向边左侧。
pub(super) fn rectangle<'a>(region: &'a PublishedRegion, cancel: CancellationToken<'_>) -> Result<(Bounds, PublishedRegionGeometry<'a>)> {
    let source = Source::open(region)?;
    require(source.walk.edge_count() == 4)?;
    source.verify_walk(&mut [0u8; 4], cancel)?;
    let first = source.point(0)?.ok_or_else(rejected)?;
    let mut bounds = Bounds { left: first[0], right: first[0], cut: first[1], top: first[1] };
    for i in 1..4 {
        let [x, y] = source.point(i)?.ok_or_else(rejected)?;
        bounds.left = bounds.left.min(x);
        bounds.right = bounds.right.max(x);
        bounds.cut = bounds.cut.min(y);
        bounds.top = bounds.top.max(y);
    }
    require(bounds.left < bounds.right && bounds.cut < bounds.top)?;
    let mut chord = None;
    for position in 0..4 {
        let edge = source.edge(position)?.ok_or_else(rejected)?;
        require(matches!(edge.edge.geometry, Segment { .. }))?;
        let [[x, y], [u, v]] = edge.points;
        require([x, u].into_iter().all(|x| x == bounds.left || x == bounds.right)
            && [y, v].into_iter().all(|y| y == bounds.cut || y == bounds.top))?;
        require((x == u) != (y == v))?;
        if y == bounds.cut && v == bounds.cut {
            require(x < u && chord.is_none())?;
            chord = Some(edge.edge.geometry);
        }
    }
    Ok((bounds, chord.ok_or_else(rejected)?))
}

/// 校验有向圆弧的横截根支。右横向半径逆时针到左横向半径恰为上半圆。
pub(super) fn arc(edge: &Edge<'_>, bounds: &Bounds, roots: [RegionCoordinate<'_>; 2]) -> Result<()> {
    let Arc { h, k, radius_squared: radius, direction: Counterclockwise } = edge.edge.geometry else { return Err(rejected()); };
    let cx = narrow(h).ok_or_else(rejected)?;
    let cy = narrow(k).ok_or_else(rejected)?;
    let r2 = radius_squared(radius).ok_or_else(rejected)?;
    let [[right, yr], [left, yl]] = edge.points;
    require(left < cx && cx < right && yl == cy && yr == cy && cy < bounds.cut)?;
    // 对同一解析圆，截线有两个横穿根且上极值严格处于窗口内。
    let top = bounds.top.sub(cy).and_then(Q::square).ok_or_else(rejected)?;
    let level = bounds.cut.sub(cy).and_then(Q::square).ok_or_else(rejected)?;
    require(level < r2 && r2 < top)?;
    let delta = r2.sub(level).ok_or_else(rejected)?;
    if delta.square_root().is_some() {
        for (index, root) in roots.into_iter().enumerate() {
            let [n, d] = parts(root.center()).ok_or_else(rejected)?;
            let canonical = Q::new(n.into(), d.into()).ok_or_else(rejected)?;
            // 等值的未约分有理数也违反冻结载荷合同，先核对实际分子和分母。
            require(root.radical().is_none() && rational_eq(root.center(), canonical))?;
            let difference = canonical.sub(cx).ok_or_else(rejected)?;
            require(difference.square() == Some(delta)
                && if index == 0 { difference < Q::ZERO } else { difference > Q::ZERO })?;
        }
    } else {
        require(algebraic_eq(roots[0], cx, Some((Negative, delta)))
            && algebraic_eq(roots[1], cx, Some((Positive, delta))))?;
    }
    Ok(())
}

/// 固定高度时有向源直线的唯一横截根。直接代入载体，独立于生产端的端点插值。
pub(super) fn line(carrier: PublishedRegionGeometry<'_>, height: Q, actual: RegionCoordinate<'_>) -> Result<()> {
    let [a, b, c] = coefficients(carrier).ok_or_else(rejected)?;
    let [an, ad] = a.parts().map(i128::from);
    let [bn, bd] = b.parts().map(i128::from);
    let [cn, cd] = c.parts().map(i128::from);
    let [yn, yd] = height.parts().map(i128::from);
    // 输入分子最多 32 位，正分母最多 16 位。分子四因子和最多 97 位，分母最多 80 位。
    let expected = Q::new(-(bn * yn * cd + cn * bd * yd) * ad, bd * yd * cd * an).ok_or_else(rejected)?;
    require(algebraic_eq(actual, expected, None))
}

pub(super) fn same(left: PublishedRegionGeometry<'_>, right: PublishedRegionGeometry<'_>, cancel: CancellationToken<'_>) -> Result<()> {
    fn record(value: PublishedRegionGeometry<'_>) -> (u8, [RegionRational<'_>; 3]) {
        match value {
            Segment { a, b, c } => (0, [a, b, c]),
            Arc { h, k, radius_squared, direction } => (if matches!(direction, Clockwise) { 1 } else { 2 }, [h, k, radius_squared]),
        }
    }
    let (left_tag, left) = record(left);
    let (right_tag, right) = record(right);
    require(left_tag == right_tag)?;
    for (actual, source) in left.into_iter().zip(right) {
        require(core::mem::discriminant(&actual.sign()) == core::mem::discriminant(&source.sign()))?;
        for (a, b) in [(actual.numerator_limbs(), source.numerator_limbs()), (actual.denominator_limbs(), source.denominator_limbs())] {
            require(a.len() == b.len())?;
            for (a, b) in a.chunks(256).zip(b.chunks(256)) {
                observe(cancel)?;
                require(a == b)?;
            }
        }
    }
    Ok(())
}
