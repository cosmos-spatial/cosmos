use super::{Arena, Edge, Point, Scalar, Search, feature::{self, Carrier}, ordered, projection};
use cosmos_foundation::Result;
use core::cmp::Ordering::Equal;

/// @brief 真弧／段内点的正距极值连接向量同时垂直两切线。
/// @note 非平行载线没有这种极值。平行段和同心弧的共同投影区间含闭端，端点投影已覆盖。
pub(super) fn between(search: &mut Search<'_, '_>, a: Edge, b: Edge) -> Result<()> {
    use Carrier::*;
    match (a.carrier, b.carrier) {
        (Line(_), Line(_)) => Ok(()),
        (Line(line), Circle { center, squared_radius, .. }) => line_circle(search, [a, b], line, center, squared_radius, false),
        (Circle { center, squared_radius, .. }, Line(line)) => line_circle(search, [b, a], line, center, squared_radius, true),
        (Circle { center: ca, squared_radius: ra, .. }, Circle { center: cb, squared_radius: rb, .. }) => {
            circles(search, [a, b], [ca, cb], [ra, rb])
        }
    }
}

fn line_circle(
    search: &mut Search<'_, '_>, [line, circle]: [Edge; 2], [a, b, c]: [Scalar; 3],
    center: Point, radius: Scalar, flipped: bool,
) -> Result<()> {
    let w = &mut search.scratch;
    let (p, _) = projection::perpendicular(w, center, [a, b, c])?;
    if !line.contains(w, p)? { return Ok(()); }
    let direction = [a, b];
    let nn = feature::norm(w, direction)?;
    for q in poles(w, center, radius, direction, nn)? {
        if circle.contains(&mut search.scratch, q)? { search.offer(ordered(p, q, flipped))?; }
    }
    Ok(())
}

fn circles(search: &mut Search<'_, '_>, [a, b]: [Edge; 2], [ca, cb]: [Point; 2], [ra, rb]: [Scalar; 2]) -> Result<()> {
    let w = &mut search.scratch;
    let direction = feature::difference(w, cb, ca)?;
    let nn = feature::norm(w, direction)?;
    if nn.sign(w)? == Equal { return Ok(()); }
    let pa = poles(w, ca, ra, direction, nn)?;
    let pb = poles(w, cb, rb, direction, nn)?;
    let included = [b.contains(w, pb[0])?, b.contains(w, pb[1])?];
    for p in pa {
        if !a.contains(&mut search.scratch, p)? { continue; }
        for (q, inside) in pb.into_iter().zip(included) {
            if inside { search.offer([p, q])?; }
        }
    }
    Ok(())
}

/// @pre 非零方向及正半径平方。返回该方向在圆上的两个对跖点。
fn poles(w: &mut Arena<'_, '_>, c: Point, radius: Scalar, n: Point, nn: Scalar) -> Result<[Point; 2]> {
    let ratio = radius.div(w, nn)?.sqrt(w)?;
    let d = feature::scale(w, n, ratio)?;
    Ok([feature::sum(w, c, d)?, feature::difference(w, c, d)?])
}
