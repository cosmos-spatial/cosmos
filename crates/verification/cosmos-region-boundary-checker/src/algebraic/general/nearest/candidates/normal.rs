use super::{Carrier, Equal, Geometry, Pair, Point, Search, SourceEdge, Value, contains, norm, order, point};
use cosmos_foundation::Result;

/// @brief 两条真曲线的内点最小时，非零连线同时沿两侧法线。
/// @note 两非平行直线没有此正距候选。平行直线及同心圆的连续候选已由端点投影覆盖。
pub(super) fn between(search: &mut Search<'_, '_>, a: SourceEdge, b: SourceEdge) -> Result<()> {
    match (a.carrier, b.carrier) {
        (Carrier::Line(_), Carrier::Line(_)) => Ok(()),
        (Carrier::Line(line), Carrier::Circle { center, rho, .. }) => line_circle(search, a, b, line, center, rho, false),
        (Carrier::Circle { center, rho, .. }, Carrier::Line(line)) => line_circle(search, b, a, line, center, rho, true),
        (Carrier::Circle { center: first, rho: r, .. }, Carrier::Circle { center: second, rho: s, .. }) => {
            circles(search, [a, b], [first, second], [r, s])
        }
    }
}

fn line_circle(
    search: &mut Search<'_, '_>, line: SourceEdge, circle: SourceEdge,
    [a, b, c]: [Value; 3], center: Point, rho: Value, flipped: bool,
) -> Result<()> {
    let g = &mut search.scratch;
    let (p, _) = point::perpendicular(g, center, [a, b, c])?;
    if !contains(g, line, p)? { return Ok(()); }
    let root = ratio_root(g, [a, b], rho)?;
    for q in circle_points(g, center, [a, b], root)? {
        if contains(&mut search.scratch, circle, q)? {
            let squared = point::squared(&mut search.scratch, p, q)?;
            search.consider(Pair { squared, points: order(p, q, flipped) })?;
        }
    }
    Ok(())
}

fn circles(
    search: &mut Search<'_, '_>, [a, b]: [SourceEdge; 2], [[x, y], [u, v]]: [Point; 2], [r, s]: [Value; 2],
) -> Result<()> {
    let g = &mut search.scratch;
    if g.cmp_point([x, y], [u, v])? == Equal { return Ok(()); }
    let direction = g.eval.construct_base(&mut g.numbers, [x, y, u, v], 24, |w, [x, y, u, v]| {
        Ok([w.sub(u, x)?, w.sub(v, y)?])
    })?;
    let a_ratio = ratio_root(g, direction, r)?;
    let b_ratio = ratio_root(g, direction, s)?;
    let a_points = circle_points(g, [x, y], direction, a_ratio)?;
    let b_points = circle_points(g, [u, v], direction, b_ratio)?;
    let b_inside = [contains(g, b, b_points[0])?, contains(g, b, b_points[1])?];
    for p in a_points {
        if !contains(&mut search.scratch, a, p)? { continue; }
        for (q, inside) in b_points.into_iter().zip(b_inside) {
            if inside {
                // 两足各依赖一个有理源根。先保留这两条共享坐标分支，再展开平方。
                let squared = point::squared(&mut search.scratch, p, q)?;
                search.consider(Pair { squared, points: [p, q] })?;
            }
        }
    }
    Ok(())
}

fn ratio_root(g: &mut Geometry<'_, '_>, [x, y]: Point, rho: Value) -> Result<Value> {
    let [radicand] = g.eval.construct_base(&mut g.numbers, [x, y, rho], 28, |w, [x, y, rho]| {
        let squared = norm(w, x, y)?;
        Ok([w.div_rational(rho, squared)?])
    })?;
    g.sqrt_rational(radicand)
}

/// @pre `root` 是 √(ρ/|direction|²)，向量严格非零，圆半径平方严格正。
fn circle_points(g: &mut Geometry<'_, '_>, [h, k]: Point, [x, y]: Point, root: Value) -> Result<[Point; 2]> {
    let [px, py, qx, qy] = g.eval.construct_base(&mut g.numbers, [h, k, x, y, root], 34, |w, [h, k, x, y, root]| {
        let dx = w.mul(x, root)?;
        let dy = w.mul(y, root)?;
        Ok([w.add(h, dx)?, w.add(k, dy)?, w.sub(h, dx)?, w.sub(k, dy)?])
    })?;
    Ok([[px, py], [qx, qy]])
}
