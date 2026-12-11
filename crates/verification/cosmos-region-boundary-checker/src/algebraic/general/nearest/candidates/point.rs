use super::{Carrier, Equal, Geometry, Pair, Point, Search, SourceEdge, Value, construct, contains, formula, norm, order};
use cosmos_foundation::Result;

pub(super) fn squared(g: &mut Geometry<'_, '_>, [x, y]: Point, [u, v]: Point) -> Result<Value> {
    let [squared] = g.eval.construct_base(&mut g.numbers, [x, y, u, v], 30, |w, [x, y, u, v]| {
        let dx = w.sub(x, u)?;
        let dy = w.sub(y, v)?;
        Ok([norm(w, dx, dy)?])
    })?;
    Ok(squared)
}

/// @brief 比较原闭端和可能的内垂足。圆的同向径向候选缺席时，真实最小值在闭端。
/// @note `p` 的两个坐标最多用一个共同底根；圆心点的距离在整条弧恒定。
pub(super) fn to_edge(search: &mut Search<'_, '_>, p: Point, edge: SourceEdge, flipped: bool) -> Result<()> {
    let foot = match edge.carrier {
        Carrier::Line(line) => perpendicular(&mut search.scratch, p, line).map(Some)?,
        Carrier::Circle { center, rho, .. } => radial(&mut search.scratch, p, center, rho)?,
    };
    if let Some((q, squared)) = foot {
        // 无限载体上的全局最小点已经属于真片段，无需再算闭端。
        if contains(&mut search.scratch, edge, q)? {
            return search.consider(Pair { squared, points: order(p, q, flipped) });
        }
    }
    for q in edge.endpoints {
        let squared = squared(&mut search.scratch, p, q)?;
        search.consider(Pair { squared, points: order(p, q, flipped) })?;
    }
    Ok(())
}

/// @brief 到无限有理载线的正交脚及平方距离。分母为严格正的法向量模方。
pub(super) fn perpendicular(g: &mut Geometry<'_, '_>, [x, y]: Point, [a, b, c]: [Value; 3]) -> Result<(Point, Value)> {
    let [x, y, squared] = g.eval.construct_base(&mut g.numbers, [x, y, a, b, c], 56, |w, [x, y, a, b, c]| {
        let ax = w.mul(a, x)?;
        let by = w.mul(b, y)?;
        let sum = w.add(ax, by)?;
        let residual = w.sub(sum, c)?;
        let nn = norm(w, a, b)?;
        let t = w.div_rational(residual, nn)?;
        let dx = w.mul(a, t)?;
        let dy = w.mul(b, t)?;
        let square = w.mul(residual, residual)?;
        Ok([w.sub(x, dx)?, w.sub(y, dy)?, w.div_rational(square, nn)?])
    })?;
    Ok(([x, y], squared))
}

/// @brief 圆心到 P 的向量 u 非零时构造 C+u√(ρs)/s，其中 s=u·u。
/// @note 同一个正外根决定两轴和平方距 s+ρ−2√(ρs)。圆心处转用真实端点。
fn radial(g: &mut Geometry<'_, '_>, [x, y]: Point, [h, k]: Point, rho: Value) -> Result<Option<(Point, Value)>> {
    let out = construct(g, [x, y, h, k, rho], 44, |w, [x, y, h, k, rho]| {
        let dx = w.sub(x, h)?;
        let dy = w.sub(y, k)?;
        let s = norm(w, dx, dy)?;
        if w.sign(s)? == Equal { return Ok(None); }
        let radicand = w.mul(rho, s)?;
        let hs = w.mul(h, s)?;
        let ks = w.mul(k, s)?;
        let raised = w.add(s, rho)?;
        let minus_two = w.integer(-2)?;
        let one = w.integer(1)?;
        Ok(Some([formula(hs, dx, radicand, s), formula(ks, dy, radicand, s), formula(raised, minus_two, radicand, one)]))
    })?;
    Ok(out.map(|[x, y, squared]| ([x, y], squared)))
}
