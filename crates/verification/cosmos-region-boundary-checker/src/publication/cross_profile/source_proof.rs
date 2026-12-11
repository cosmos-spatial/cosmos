//! 对两份原发布目录逐游走证明投影摘要，作为后续区间覆盖的输入。

use super::super::{slots, source};
use crate::{PublishedRegion, PublishedRegionEdge, PublishedRegionWalk, error::{observe, rejected, require}, publication::window::source::point};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::{
    RegionComponentKind::{Exterior, Hole, Interior},
    cross_profile::{Contour, Curve, ProfileSide, Projection},
    window_clip::{ClipPoint, ClipRational as Q},
};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) struct CheckedProjection<'a>(Projection<'a>);

impl<'a> CheckedProjection<'a> {
    pub fn shells(&self) -> &'a [Contour] { self.0.shells }
    pub fn holes(&self) -> &'a [Contour] { self.0.holes }
}

/// @brief 从实际发布游走验证每份摘要的载体、方向、完整投影和材料归属。
/// @post 每个原游走被核验恰一次，壳/孔各按严格分离的横区间排序，孔从属于其投影壳。
/// @return 摘要遗漏、额外记录、错误几何或归属均拒绝。取消和预算错误直接返回。
/// @complexity W 个游走、H 个孔，时间 O(W+H log(W+1))，独占暂存 O(W)。
pub(super) fn verify<'a>(
    region: &PublishedRegion, input: usize, projection: Projection<'a>,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<CheckedProjection<'a>> {
    observe(cancel)?;
    let mut seen = slots::<u8>(ledger, region.walk_count(), cancel)?;
    for (list, hole) in [(projection.shells, false), (projection.holes, true)] {
        let mut previous_end = None;
        for contour in list {
            observe(cancel)?;
            let [lo, hi] = contour.range;
            require(lo < hi && previous_end.is_none_or(|end| end < lo))?;
            previous_end = Some(hi);
            let walk = match contour.middle {
                None => circle(region, input, contour, hole)?,
                Some(middle) => {
                    require(!hole)?;
                    capsule(region, input, contour, middle)?
                }
            };
            let mark = seen.as_mut_slice().get_mut(walk).ok_or_else(rejected)?;
            require(*mark == 0)?;
            *mark = 1;
        }
    }
    for &mark in seen.as_slice() {
        observe(cancel)?;
        require(mark == 1)?;
    }
    for hole in projection.holes {
        observe(cancel)?;
        let after = projection.shells.partition_point(|shell| shell.range[0] < hole.range[0]);
        let shell = projection.shells.get(after.checked_sub(1).ok_or_else(rejected)?).ok_or_else(rejected)?;
        require(shell.axis == hole.axis && hole.range[1] < shell.range[1])?;
        let shell_edge = region.edge(shell.left.top_source[1]).ok_or_else(rejected)?;
        let hole_edge = region.edge(hole.left.top_source[1]).ok_or_else(rejected)?;
        require(shell_edge.left_component == hole_edge.left_component)?;
    }
    Ok(CheckedProjection(projection))
}

struct Row<'a> {
    id: usize,
    edge: PublishedRegionEdge<'a>,
    points: [ClipPoint; 2],
}

fn row<'a>(
    region: &'a PublishedRegion, input: usize, reference: [usize; 2], curve: Curve, clockwise: bool,
) -> Result<Row<'a>> {
    let [owner, id] = reference;
    require(owner == input)?;
    let edge = region.edge(id).ok_or_else(rejected)?;
    require(source::geometry(edge.geometry) == Some((curve, clockwise)))?;
    let [a, b] = edge.endpoints;
    let points = [point(region, a)?.ok_or_else(rejected)?, point(region, b)?.ok_or_else(rejected)?];
    Ok(Row { id, edge, points })
}

fn circle(region: &PublishedRegion, input: usize, contour: &Contour, hole: bool) -> Result<usize> {
    let sides = contour.left;
    let Curve::Circle([h, axis, square]) = sides.top else { return Err(rejected()); };
    require(contour.right == sides && sides.bottom == sides.top && contour.axis == axis && contour.joins == [h; 2]
        && square > Q::ZERO)?;
    let top = row(region, input, sides.top_source, sides.top, hole)?;
    let bottom = row(region, input, sides.bottom_source, sides.bottom, hole)?;
    // 已发布圆上的轴交点分别位于圆心两侧，由符号和载体方程唯一确定。
    let [lo, hi] = if hole { top.points } else { [top.points[1], top.points[0]] };
    require(lo[1] == axis && hi[1] == axis && lo[0] < h && h < hi[0]
        && contour.range == [lo[0], hi[0]] && bottom.points == [top.points[1], top.points[0]])?;
    check_extrema([sides.top; 2], h, h, axis, contour.range)?;
    check_walk(region, [&top, &bottom], hole)
}

fn capsule(region: &PublishedRegion, input: usize, contour: &Contour, middle: ProfileSide) -> Result<usize> {
    let [left, right] = [contour.left, contour.right];
    for side in [left, right] {
        require(side.top == side.bottom && side.top_source == side.bottom_source)?;
    }
    let (Curve::Circle([a, k1, s1]), Curve::Circle([b, k2, s2])) = (left.top, right.top) else { return Err(rejected()); };
    require(contour.axis == k1 && k1 == k2 && s1 == s2 && s1 > Q::ZERO && a < b)?;
    let top = row(region, input, middle.top_source, middle.top, false)?;
    let bottom = row(region, input, middle.bottom_source, middle.bottom, false)?;
    let l = row(region, input, left.top_source, left.top, false)?;
    let r = row(region, input, right.top_source, right.top, false)?;
    let [[top_b, upper], [top_a, top_y]] = top.points;
    let [[bottom_a, lower], [bottom_b, bottom_y]] = bottom.points;
    require(top_a == a && bottom_a == a && top_b == b && bottom_b == b
        && contour.joins == [a, b] && upper == top_y && lower == bottom_y
        && line_at(middle.top, upper) && line_at(middle.bottom, lower))?;
    let upper_radius = upper.sub(k1).ok_or_else(rejected)?;
    require(upper_radius > Q::ZERO && upper_radius.square() == Some(s1) && k1.sub(lower) == Some(upper_radius)
        && l.points == [[a, upper], [a, lower]] && r.points == [[b, lower], [b, upper]])?;
    // 真实端点、方向和直径确定左右半圆。摘要的外端仍须满足各自载体方程。
    check_extrema([left.top, right.top], a, b, k1, contour.range)?;
    check_walk(region, [&bottom, &r, &top, &l], false)
}

fn line_at(curve: Curve, y: Q) -> bool {
    let Curve::Line([a, b, c]) = curve else { return false; };
    a == Q::ZERO && b.parts() == [1, 1] && c.parts()[1] == 1 && c.add(y) == Some(Q::ZERO)
}

fn check_extrema([left, right]: [Curve; 2], a: Q, b: Q, axis: Q, [lo, hi]: [Q; 2]) -> Result<()> {
    require(lo < a && b < hi && left.height(axis, lo) == Some(Q::ZERO) && right.height(axis, hi) == Some(Q::ZERO))
}

fn check_walk<const N: usize>(region: &PublishedRegion, rows: [&Row<'_>; N], hole: bool) -> Result<usize> {
    let first = rows[0];
    let walk_id = first.edge.walk;
    let walk = region.walk(walk_id).ok_or_else(rejected)?;
    let left = walk.left_component;
    let right = first.edge.right_component;
    let is_interior = region.component(left).ok_or_else(rejected)?.kind == Interior;
    let kind = region.component(right).ok_or_else(rejected)?.kind;
    require(is_interior && walk.edge_count() == N && if hole { kind == Hole } else { kind == Exterior && right == 0 })?;
    let begin = rows.iter().position(|row| walk.edge(0) == Some(row.id)).ok_or_else(rejected)?;
    for i in 0..N {
        let row = rows[(begin + i) % N];
        let next = rows[(begin + i + 1) % N];
        require(walk.edge(i) == Some(row.id) && row.edge.walk == walk_id && row.edge.left_component == left
            && row.edge.right_component == right && row.edge.successor == next.id
            && row.edge.endpoints[1] == next.edge.endpoints[0])?;
    }
    Ok(walk_id)
}

pub(super) fn control_bytes() -> u64 {
    use core::mem::size_of;
    size_of::<(
        [CheckedProjection<'_>; 4], [PublishedRegionWalk<'_>; 4], [Row<'_>; 12], [Result<Row<'_>>; 8],
        [Option<&Contour>; 6], [Result<CheckedProjection<'_>>; 4], [BudgetedScratch<'_, u8>; 3],
        [ProfileSide; 10], [ClipPoint; 18], [Q; 60], [usize; 48], [CancellationToken<'_>; 6],
    )>() as u64
}
