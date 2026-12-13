//! 两侧真闭片段的常数个候选。端点、内点法向和相交分别处理。
mod intersection;
mod normal;
pub(super) mod projection;

use super::{Search, arena::Arena, feature::{self, Edge, Feature, Point}, scalar::Scalar};
use cosmos_foundation::Result;
use core::cmp::Ordering::Equal;

pub(super) fn visit(search: &mut Search<'_, '_>, a: Feature, b: Feature) -> Result<()> {
    match (a, b) {
        (Feature::Point(a), Feature::Point(b)) => search.offer([a, b]),
        (Feature::Point(p), Feature::Curve(edge)) => projection::to_edge(search, p, edge, false),
        (Feature::Curve(edge), Feature::Point(p)) => projection::to_edge(search, p, edge, true),
        (Feature::Curve(a), Feature::Curve(b)) => {
            if let Some(point) = intersection::find(&mut search.scratch, a, b)? {
                return search.common(point);
            }
            for p in a.ends { projection::to_edge(search, p, b, false)?; }
            for p in b.ends { projection::to_edge(search, p, a, true)?; }
            normal::between(search, a, b)
        }
    }
}

pub(super) fn incident(w: &mut Arena<'_, '_>, feature: Feature, p: Point) -> Result<bool> {
    match feature {
        Feature::Point(q) => Ok(feature::compare(w, p, q)? == Equal),
        Feature::Curve(edge) => on_edge(w, edge, p),
    }
}

pub(super) fn on_edge(w: &mut Arena<'_, '_>, edge: Edge, p: Point) -> Result<bool> {
    use feature::Carrier::*;
    let equal = match edge.carrier {
        Line([a, b, c]) => dot(w, [a, b], p)?.compare(w, c)? == Equal,
        Circle { center, squared_radius, .. } => feature::distance(w, center, p)?.compare(w, squared_radius)? == Equal,
    };
    Ok(equal && edge.contains(w, p)?)
}

pub(super) fn dot(w: &mut Arena<'_, '_>, a: Point, b: Point) -> Result<Scalar> {
    let [x, y] = [a[0].mul(w, b[0])?, a[1].mul(w, b[1])?];
    x.add(w, y)
}

fn ordered(a: Point, b: Point, flipped: bool) -> [Point; 2] { if flipped { [b, a] } else { [a, b] } }
