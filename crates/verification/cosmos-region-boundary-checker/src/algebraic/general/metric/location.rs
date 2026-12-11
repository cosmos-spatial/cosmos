//! 以正 x 射线验证面材料包含。余曲和孤点不改变面绕数。
use super::{AlgebraicDistanceSource, Search, arena::Arena, candidate, feature::{Carrier, Edge, Feature, Point}, scalar::Scalar};
use super::super::nearest::{Bounds, Tree};
use crate::error::{capacity_error, observe, rejected, require};
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;
use core::cmp::Ordering::{Equal, Greater, Less};

/// @brief 无边界接触时，各连通输入片段在目标闭材料中的归属为常数。
/// @note 每条边取一个实际端点，足以覆盖所有边界分量和所有余曲。孤点直接检查。
/// 外壳与孔采用发布方向；统计所有命中片段，双向均检查直至取得公共点。
pub(super) fn find(
    sources: [AlgebraicDistanceSource<'_>; 2], trees: [&Tree<'_>; 2], search: &mut Search<'_, '_>,
) -> Result<()> {
    for side in 0..2 {
        let [src, target] = [sources[side], sources[1 - side]];
        let area = target.area_count();
        if area == 0 { continue; }
        let tree = trees[1 - side];
        if trees[side].bounds().separate(tree.bounds()) { continue; }
        for i in 0..src.count()? {
            observe(search.scratch.cancel)?;
            search.reset();
            let p = src.read(i, &mut search.scratch)?.representative();
            let bounds = Bounds(Feature::Point(p).bounds(&mut search.scratch)?);
            if bounds.separate(tree.bounds()) { continue; }
            if contains(&mut search.scratch, tree, target, p, bounds)? {
                search.witness = super::Witness::Contained { source: side, feature: i };
                return search.common(p);
            }
        }
    }
    Ok(())
}

fn contains(w: &mut Arena<'_, '_>, tree: &Tree<'_>, target: AlgebraicDistanceSource<'_>, p: Point, bounds: Bounds) -> Result<bool> {
    let mut winding = 0i64;
    let count = target.area_count();
    let hit = tree.visit_ray(bounds, w.ledger, w.cancel, |id| {
        if id >= count { return Ok(false); }
        let checkpoint = w.mark();
        let Feature::Curve(edge) = target.read(id, w)? else { return Err(rejected()); };
        let (on, delta) = crossing(w, edge, p)?;
        winding = winding.checked_add(delta).ok_or_else(capacity_error)?;
        w.trim(checkpoint);
        Ok(on)
    })?;
    if hit { return Ok(true); }
    require((0..=1).contains(&winding))?;
    Ok(winding == 1)
}

/// @brief 实际闭载体命中循环，穿越计数采用包含低端、不包含高端的规则。
/// @note 仅弧内的水平相切不改变绕数。恰在弧端的水平相切按真实邻近弧段的高低处理。
fn crossing(w: &mut Arena<'_, '_>, edge: Edge, p: Point) -> Result<(bool, i64)> {
    let [x, y] = p;
    let [a, b] = edge.ends;
    if let Carrier::Line([u, v, c]) = edge.carrier {
        let low = a[1].compare(w, y)?;
        let high = b[1].compare(w, y)?;
        if low == high {
            return Ok((low == Equal && edge.contains(w, p)?, 0));
        }
        let level = v.mul(w, y)?;
        let ix = c.sub(w, level)?.div(w, u)?;
        let side = ix.compare(w, x)?;
        if side == Equal { return Ok((true, 0)); }
        let step = if side == Greater && low != Greater && high == Greater { 1 }
            else if side == Greater && high != Greater && low == Greater { -1 } else { 0 };
        return Ok((false, step));
    }
    let Carrier::Circle { center: [h, k], squared_radius, direction } = edge.carrier else { return Err(rejected()); };
    if candidate::on_edge(w, edge, p)? { return Ok((true, 0)); }
    let dy = y.sub(w, k)?;
    let yy = dy.square(w)?;
    let spare = squared_radius.sub(w, yy)?;
    let order = spare.sign(w)?;
    if order == Less { return Ok((false, 0)); }
    let amount = if order == Equal { Scalar::ZERO } else { spare.sqrt(w)? };
    let roots = if order == Equal { [Some(h), None] } else { [Some(h.add(w, amount)?), Some(h.sub(w, amount)?)] };
    let mut delta = 0;
    for ix in roots.into_iter().flatten() {
        if ix.compare(w, x)? != Greater || !edge.contains(w, [ix, y])? { continue; }
        let mut derivative = ix.compare(w, h)?;
        if matches!(direction, ArcDirection::Clockwise) { derivative = derivative.reverse(); }
        let down = order == Equal && dy.sign(w)? == Less;
        let begin = a[1].compare(w, y)? == Equal && a[0].compare(w, ix)? == Equal;
        let end = b[1].compare(w, y)? == Equal && b[0].compare(w, ix)? == Equal;
        delta += if begin { i64::from(derivative == Greater || down) }
            else if end { -i64::from(derivative == Less || down) }
            else { match derivative { Greater => 1, Less => -1, Equal => 0 } };
    }
    Ok((false, delta))
}
