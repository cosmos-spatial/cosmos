use super::{
    super::{PublishedRegionGeometry, RegionPoint, payload::Payload},
    directory::{Directory, edge_key}, geometry::center, matching::Matching,
    number::{Numbers, circle, point_input}, source,
};
use crate::{Disk, error::{observe, rejected, require}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, CanonicalCarrier, QuadraticInputLimbs, RationalInputLimbs};
use cosmos_region_boundary::RegionComponentKind;
use core::cmp::Ordering;

/// @brief 从真实冻结载荷确认每个已核来源组的完整边界和全局编号。
/// @post 不读生产穿越点。两异心圆最多有两个公共点，经证实的两个真根恰好穷尽；
/// 其连线左右决定哪一条 CCW 弧暴露。单圆对照原中心和原直径的规范锚点。
/// 完整匹配已证明组间严格分离，两个简单弧形成的每组只有一个内部和一个外部。
/// @complexity G 个组 O(G) 次检查，使用一份可复用的多字工作区。
pub(super) fn check(
    data: &Payload<'_>, input: &[Disk], matching: &Matching<'_>, directory: &Directory<'_>,
    numbers: &mut Numbers<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<()> {
    data.verify_directory()?;
    let outside = data.component(0)?;
    require(outside.kind == RegionComponentKind::Exterior && outside.member_count() == data.shape.edges)?;
    let mut previous_point = None::<RegionPoint<'_>>;
    for point in 0..data.shape.points {
        observe(cancel)?;
        let value = data.point(point)?;
        if let Some(previous) = previous_point {
            require(numbers.order(previous.0.map(QuadraticInputLimbs::from), value.0.map(QuadraticInputLimbs::from))? == Ordering::Less)?;
        }
        previous_point = Some(value);
    }

    let mut previous_edge = None;
    for (stable, &edge) in directory.edges.sources().iter().enumerate() {
        observe(cancel)?;
        let record = data.edge(stable)?;
        let disk = input[matching.groups()[edge / 2][edge % 2]];
        let PublishedRegionGeometry::Arc { h, k, radius_squared, direction: ArcDirection::Counterclockwise } = record.geometry
            else { return Err(rejected()); };
        source::circle([h.into(), k.into(), radius_squared.into()], disk)?;
        let key = edge_key(disk, record.endpoints[0]);
        require(previous_edge.is_none_or(|previous| previous < key))?;
        previous_edge = Some(key);
        require(outside.member(stable) == Some(stable))?;
    }

    let mut previous_start = None;
    for (walk, &group) in directory.walks.sources().iter().enumerate() {
        observe(cancel)?;
        let component = data.component(walk + 1)?;
        require(component.kind == RegionComponentKind::Interior && component.members == [walk as u32])?;
        let sorted = data.walk(walk)?;
        let [ea, eb] = [directory.edges.number(2 * group)?, directory.edges.number(2 * group + 1)?];
        let start = ea.min(eb);
        require(sorted.edges == [start as u32, ea.max(eb) as u32] && sorted.left_component == walk + 1)?;
        require(previous_start.is_none_or(|previous| previous < start))?;
        previous_start = Some(start);
        let [a, b] = [data.edge(ea)?, data.edge(eb)?];
        for (record, next) in [(&a, eb), (&b, ea)] {
            require(record.walk == walk && record.left_component == walk + 1
                && record.right_component == 0 && record.successor == next)?;
        }
        let [p, q] = a.endpoints;
        require([q, p] == b.endpoints && p != q)?;
        require(p == directory.points.number(2 * group)? && q == directory.points.number(2 * group + 1)?)?;
        let [first, second] = matching.groups()[group];
        let points = [data.point(p)?, data.point(q)?];
        if first == second {
            for (side, point) in points.into_iter().enumerate() {
                source::anchor(point.0.map(QuadraticInputLimbs::from), input[first], side == 0)?;
            }
        } else {
            check_crossing([input[first], input[second]], [a.geometry, b.geometry], points, p < q, numbers)?;
        }
    }
    Ok(())
}

fn check_crossing(
    disks: [Disk; 2], actual: [PublishedRegionGeometry<'_>; 2], points: [RegionPoint<'_>; 2],
    first_before_second: bool, numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    let [a, b] = disks.map(center);
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    require(dx != 0 || dy != 0)?;
    // Jv=(-dy,dx)。两个不同真根沿 Jv 分居足点两侧。
    // 核冻结点的精确全局次序即可区分左右，无需重算生产根轴或借其分支。
    require(first_before_second == (dy > 0 || (dy == 0 && dx < 0)))?;
    let mut coefficients = |arc| {
        let PublishedRegionGeometry::Arc { h, k, radius_squared, .. } = arc else { return Err(rejected()); };
        let [h, k, r] = [h, k, radius_squared].map(RationalInputLimbs::from);
        Ok([numbers.rational(h)?, numbers.rational(k)?, numbers.rational(r)?])
    };
    let [a, b] = [coefficients(actual[0])?, coefficients(actual[1])?];
    let [a, b] = [CanonicalCarrier::Circle(circle(&a)), CanonicalCarrier::Circle(circle(&b))];
    for point in points {
        let coords = numbers.coordinates(point)?;
        let values = numbers.as_point(&coords)?;
        let point = point_input(&values);
        let mut predicates = numbers.predicates()?;
        require(predicates.point_membership(point, a)? && predicates.point_membership(point, b)?)?;
    }
    Ok(())
}
