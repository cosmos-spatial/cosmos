//! 片段候选覆盖边界极值、内点驻点与零距。所有端点判断使用实际闭区间。
mod intersection;
mod normal;
mod point;

use super::{DistanceSource, Geometry, Pair, Point, Search, Value};
use crate::algebraic::general::geometry::{Carrier, SourceEdge};
use crate::error::rejected;
use cosmos_foundation::Result;
use cosmos_intersection::{ArcDirection, algebraic_pair::AlgebraicCoordinateFormula};
use cosmos_numeric::{RadicalExpression, RadicalWorkspace};
use core::cmp::Ordering::{Equal, Greater, Less};

/// @brief 枚举两个真实闭片段或整纳米点的常数个精确候选。
/// @note 几何存在正距最小值时，两点中至少一个是端点，或两点的连接线垂直于各自切线。
/// 对平行段，共同投影区间含一侧端点。对同心弧，共同方向区间同样含一侧端点。
/// @complexity 固定次数的局部精确构造和比较，宽度取实际有理分量，数值暂存按次复用。
pub(super) fn visit(search: &mut Search<'_, '_>, [a, b]: [DistanceSource<'_>; 2], [i, j]: [usize; 2]) -> Result<()> {
    search.reset()?;
    search.leaf = [i, j];
    let g = &mut search.scratch;
    match (a.is_point(), b.is_point()) {
        (true, true) => {
            let points = [a.point_in(g)?, b.point_in(g)?];
            let squared = point::squared(g, points[0], points[1])?;
            search.consider(Pair { squared, points })
        }
        (true, false) | (false, true) => {
            let flipped = b.is_point();
            let (source, edges, id) = if flipped { (b, a, i) } else { (a, b, j) };
            let p = source.point_in(g)?;
            let edge = SourceEdge::from_raw(edges.edge(id, g.eval.cancel)?, &mut g.numbers, &mut g.eval)?;
            point::to_edge(search, p, edge, flipped)
        }
        (false, false) => {
            let left = SourceEdge::from_raw(a.edge(i, g.eval.cancel)?, &mut g.numbers, &mut g.eval)?;
            let right = SourceEdge::from_raw(b.edge(j, g.eval.cancel)?, &mut g.numbers, &mut g.eval)?;
            if let Some(p) = intersection::point(g, left, right)? {
                let squared = g.integer(0)?;
                search.consider(Pair { squared, points: [p; 2] })?;
                search.common = true;
                return Ok(());
            }
            for p in left.endpoints { point::to_edge(search, p, right, false)?; }
            for p in right.endpoints { point::to_edge(search, p, left, true)?; }
            normal::between(search, left, right)
        }
    }
}

pub(super) fn integer(g: &mut Geometry<'_, '_>, point: cosmos_pointset_checker::Point) -> Result<Point> {
    Ok([g.integer(i64::from(point.x()))?, g.integer(i64::from(point.y()))?])
}

/// @pre `p` 已精确证明在该边的无限载体上。圆心和两端点来自同一圆。
pub(super) fn contains(g: &mut Geometry<'_, '_>, edge: SourceEdge, p: Point) -> Result<bool> {
    let [mut a, mut b] = edge.endpoints;
    match (edge.carrier, edge.arc) {
        (Carrier::Line(_), None) => {
            if g.cmp_point(a, b)? == Greater { core::mem::swap(&mut a, &mut b); }
            Ok(g.cmp_point(a, p)? != Greater && g.cmp_point(p, b)? != Greater)
        }
        (Carrier::Circle { center, .. }, Some(direction)) => {
            if matches!(direction, ArcDirection::Clockwise) { core::mem::swap(&mut a, &mut b); }
            let [ap, pb] = [g.angle(center, a, p)? != Greater, g.angle(center, p, b)? != Greater];
            Ok(match g.angle(center, a, b)? {
                Greater => ap || pb,
                Less => ap && pb,
                Equal => return Err(rejected()),
            })
        }
        _ => Err(rejected()),
    }
}

fn construct<const N: usize, const M: usize>(
    g: &mut Geometry<'_, '_>, values: [Value; N], rows: usize,
    mut action: impl FnMut(&mut RadicalWorkspace<'_, '_, '_>, [usize; N]) -> Result<Option<[AlgebraicCoordinateFormula; M]>>,
) -> Result<Option<[Value; M]>> {
    let output = g.eval.construct(&mut g.numbers, values, rows, |w, values| {
        Ok(action(w, values.map(|v| v.numerator.constant))?.map_or([None; M], |values| values.map(Some)))
    })?;
    if output.iter().all(Option::is_none) { return Ok(None); }
    let mut result = [Value::UNSET; M];
    for (out, value) in result.iter_mut().zip(output) { *out = value.ok_or_else(rejected)?; }
    Ok(Some(result))
}

fn norm(w: &mut RadicalWorkspace<'_, '_, '_>, x: usize, y: usize) -> Result<usize> {
    let xx = w.mul(x, x)?;
    let yy = w.mul(y, y)?;
    w.add(xx, yy)
}

fn formula(constant: usize, weight: usize, radicand: usize, denominator: usize) -> AlgebraicCoordinateFormula {
    AlgebraicCoordinateFormula { numerator: RadicalExpression { constant, weight, radicand }, denominator }
}

fn order(p: Point, q: Point, flipped: bool) -> [Point; 2] { if flipped { [q, p] } else { [p, q] } }
