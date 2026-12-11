use super::{Carrier, Geometry, Point, SourceEdge, contains};
use cosmos_foundation::Result;
use cosmos_intersection::algebraic_pair::{AlgebraicCarrier, AlgebraicPair, intersect_algebraic_carriers};

/// @brief 载体交只提供实根，零距还要求该根位于两条实际闭片段内。
/// @note 载体重合时，闭区间或圆周闭真弧的非空交必包含某个原端点。
pub(super) fn point(g: &mut Geometry<'_, '_>, a: SourceEdge, b: SourceEdge) -> Result<Option<Point>> {
    let [x, y, z] = a.carrier.coefficients();
    let [u, v, t] = b.carrier.coefficients();
    let mut coincident = false;
    let cancel = g.eval.cancel;
    let roots = g.eval.construct(&mut g.numbers, [x, y, z, u, v, t], 140, |w, values| {
        let [x, y, z, u, v, t] = values.map(|n| n.numerator.constant);
        let carrier = |kind, values| match kind {
            Carrier::Line(_) => AlgebraicCarrier::Line(values),
            Carrier::Circle { .. } => AlgebraicCarrier::Circle(values),
        };
        match intersect_algebraic_carriers(w, carrier(a.carrier, [x, y, z]), carrier(b.carrier, [u, v, t]))? {
            AlgebraicPair::Empty => Ok([None; 4]),
            AlgebraicPair::Coincident => { coincident = true; Ok([None; 4]) }
            AlgebraicPair::One(p) => Ok([Some(p.0[0]), Some(p.0[1]), None, None]),
            AlgebraicPair::Two([p, q]) => Ok([Some(p.0[0]), Some(p.0[1]), Some(q.0[0]), Some(q.0[1])]),
        }
    })?;
    crate::error::observe(cancel)?;
    if coincident {
        for p in a.endpoints { if contains(g, b, p)? { return Ok(Some(p)); } }
        for q in b.endpoints { if contains(g, a, q)? { return Ok(Some(q)); } }
    }
    let [x, y, u, v] = roots;
    for (x, y) in [(x, y), (u, v)] {
        if let (Some(x), Some(y)) = (x, y) {
            let p = [x, y];
            if contains(g, a, p)? && contains(g, b, p)? { return Ok(Some(p)); }
        }
    }
    Ok(None)
}
