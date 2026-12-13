use super::{Arena, Edge, Point, Scalar, Search, dot, feature::{self, Carrier}, ordered};
use cosmos_foundation::Result;
use core::cmp::Ordering::Equal;

/// @brief 投影到无限载体；若最优垂足在闭片段外，真最小值必在至少一个端点。
/// @note 圆心处所有圆弧点等距。平方距离和足点共享同一个实际非负根。
pub(super) fn to_edge(search: &mut Search<'_, '_>, p: Point, edge: Edge, flipped: bool) -> Result<()> {
    let w = &mut search.scratch;
    let projected = match edge.carrier {
        Carrier::Line(line) => Some(perpendicular(w, p, line)?),
        Carrier::Circle { center, squared_radius, .. } => radial(w, p, center, squared_radius)?,
    };
    if let Some((q, squared)) = projected && edge.contains(w, q)? {
        return search.offer_squared(ordered(p, q, flipped), squared);
    }
    for q in edge.ends { search.offer(ordered(p, q, flipped))?; }
    Ok(())
}

pub(in crate::algebraic::general::metric) fn perpendicular(w: &mut Arena<'_, '_>, p: Point, [a, b, c]: [Scalar; 3]) -> Result<(Point, Scalar)> {
    let normal = [a, b];
    let nn = feature::norm(w, normal)?;
    let k = dot(w, normal, p)?.sub(w, c)?;
    let t = k.div(w, nn)?;
    let n = feature::scale(w, normal, t)?;
    let foot = feature::difference(w, p, n)?;
    Ok((foot, k.mul(w, t)?))
}

pub(in crate::algebraic::general::metric) fn radial(w: &mut Arena<'_, '_>, p: Point, center: Point, radius: Scalar) -> Result<Option<(Point, Scalar)>> {
    let u = feature::difference(w, p, center)?;
    let uu = feature::norm(w, u)?;
    if uu.sign(w)? == Equal { return Ok(None); }
    // 两轴和距离式共用 √(ρ·|u|²)，避免为等价的径向构造引入不同根。
    let root = radius.mul(w, uu)?.sqrt(w)?;
    let ratio = root.div(w, uu)?;
    let displacement = feature::scale(w, u, ratio)?;
    let q = feature::sum(w, center, displacement)?;
    let two_root = root.add(w, root)?;
    let squared = uu.add(w, radius)?.sub(w, two_root)?;
    Ok(Some((q, squared)))
}
