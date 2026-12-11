use super::{Arena, Edge, Point, Scalar, dot, feature::{self, Carrier}};
use cosmos_foundation::Result;
use core::cmp::Ordering::{Equal, Less};

#[derive(Clone, Copy)]
enum Roots { Finite([Option<Point>; 2]), Coincident }

impl Roots {
    const EMPTY: Self = Self::Finite([None; 2]);
    fn one(p: Point) -> Self { Self::Finite([Some(p), None]) }
}

/// @brief 核对载体交点在两条真闭片段内。重合载体的非空交含至少一侧闭端。
pub(super) fn find(w: &mut Arena<'_, '_>, a: Edge, b: Edge) -> Result<Option<Point>> {
    use Carrier::*;
    let roots = match (a.carrier, b.carrier) {
        (Line(a), Line(b)) => lines(w, a, b)?,
        (Line(line), Circle { center, squared_radius, .. }) | (Circle { center, squared_radius, .. }, Line(line)) => {
            line_circle(w, line, center, squared_radius)?
        }
        (Circle { center: a, squared_radius: r, .. }, Circle { center: b, squared_radius: s, .. }) => {
            circles(w, a, r, b, s)?
        }
    };
    match roots {
        Roots::Coincident => {
            for (edge, other) in [(a, b), (b, a)] {
                for p in edge.ends {
                    if other.contains(w, p)? { return Ok(Some(p)); }
                }
            }
        }
        Roots::Finite(points) => {
            for p in points.into_iter().flatten() {
                if a.contains(w, p)? && b.contains(w, p)? { return Ok(Some(p)); }
            }
        }
    }
    Ok(None)
}

fn lines(w: &mut Arena<'_, '_>, [a, b, c]: [Scalar; 3], [d, e, f]: [Scalar; 3]) -> Result<Roots> {
    let [ae, bd] = [a.mul(w, e)?, b.mul(w, d)?];
    let determinant = ae.sub(w, bd)?;
    let [ce, bf, af, cd] = [c.mul(w, e)?, b.mul(w, f)?, a.mul(w, f)?, c.mul(w, d)?];
    let [x, y] = [ce.sub(w, bf)?, af.sub(w, cd)?];
    if determinant.sign(w)? == Equal {
        return Ok(if x.sign(w)? == Equal && y.sign(w)? == Equal { Roots::Coincident } else { Roots::EMPTY });
    }
    Ok(Roots::one([x.div(w, determinant)?, y.div(w, determinant)?]))
}

fn line_circle(w: &mut Arena<'_, '_>, [a, b, c]: [Scalar; 3], center: Point, rho: Scalar) -> Result<Roots> {
    let normal = [a, b];
    let nn = feature::norm(w, normal)?;
    let at_center = dot(w, normal, center)?;
    let h = c.sub(w, at_center)?;
    let hh = h.square(w)?;
    let delta = rho.mul(w, nn)?.sub(w, hh)?;
    let side = delta.sign(w)?;
    if side == Less { return Ok(Roots::EMPTY); }
    let scale = h.div(w, nn)?;
    let displacement = feature::scale(w, normal, scale)?;
    let foot = feature::sum(w, center, displacement)?;
    if side == Equal { return Ok(Roots::one(foot)); }
    let t = delta.sqrt(w)?.div(w, nn)?;
    let tangent = [b.neg(w)?, a];
    let v = feature::scale(w, tangent, t)?;
    Ok(Roots::Finite([Some(feature::sum(w, foot, v)?), Some(feature::difference(w, foot, v)?)]))
}

fn circles(w: &mut Arena<'_, '_>, a: Point, r: Scalar, b: Point, s: Scalar) -> Result<Roots> {
    let n = feature::difference(w, b, a)?;
    let nn = feature::norm(w, n)?;
    if nn.sign(w)? == Equal {
        return Ok(if r.compare(w, s)? == Equal { Roots::Coincident } else { Roots::EMPTY });
    }
    // 用圆心差求等幂轴，避免绝对坐标平方的消减。
    let two = Scalar::integer(w, 2)?;
    let half = r.sub(w, s)?.add(w, nn)?.div(w, two)?;
    let origin = dot(w, n, a)?;
    let c = origin.add(w, half)?;
    line_circle(w, [n[0], n[1], c], a, r)
}
