use crate::ClearanceSupport;
use cosmos_pointset::Point;
use super::{Candidate, Exact, Factor, MAX_EVENTS, Parameter, Query, Square};
use core::cmp::Ordering::{Greater, Less};
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_intersection::ArcDirection;
use cosmos_support_checker::DirectedFragment;

type Pair = [i128; 2];

/// @brief 构造从 A 到 B 的全参数直线上，各最近特征比较式的全部根和有序出现。
/// @pre 查询已核对 P0 输入。s²>8×10¹⁸ 时由入口使用输入中的支撑点给出严格上界。
/// @post 两域端永远出现，重根占两个位置。不在此截断或判断最终命中。
/// @complexity 至多 12 次出现、66 次插入比较。借用独占数值区，失败不交付部分候选。
pub fn build_events(query: Query, work: &mut Exact<'_, '_>) -> Result<Candidate> {
    let s = i128::from(query.threshold);
    let ss = s * s;
    if ss > 8_000_000_000_000_000_000 { return Err(Error::new(ErrorCode::ContractMismatch)); }
    let [a, b] = query.path.map(|p| [i128::from(p.x()), i128::from(p.y())]);
    let d = diff(b, a);
    let mut factors = [Factor::Constant(Greater); 6];
    let mut union = false;
    match query.target {
        ClearanceSupport::Point(p) => {
            factors[4] = circle(diff(a, xy(p)), d, Square::integer(ss), work)?;
        }
        ClearanceSupport::Circle { center, through } => {
            let u = diff(xy(through), xy(center));
            radial(&mut factors, diff(a, xy(center)), d, dot(u, u), s, work)?;
        }
        ClearanceSupport::Fragment(fragment) => {
            fragment_factors(&mut factors, &mut union, fragment, a, d, s, work)?;
        }
    }
    let mut result = Candidate { factors, union, order: [0; MAX_EVENTS], len: 0 };
    sort_occurrences(&mut result, work)?;
    Ok(result)
}

fn xy(p: Point) -> Pair { [i128::from(p.x()), i128::from(p.y())] }

// 整圆不受方向门限限制。点和整圆均不添加人为端点，前四槽恒正。
fn radial(
    factors: &mut [Factor; 6], w: Pair, d: Pair, r: i128, s: i128, work: &mut Exact<'_, '_>,
) -> Result<()> {
    let outer = Square { u: r + s * s, v: 2 * s, r };
    factors[4] = circle(w, d, outer, work)?;
    // s=R 的圆心仍为等号；s>R 时不存在内界。
    if s * s <= r {
        factors[5] = circle(w, d, Square { v: -2 * s, ..outer }, work)?;
    }
    Ok(())
}

fn fragment_factors(
    factors: &mut [Factor; 6], union: &mut bool, fragment: DirectedFragment,
    a: Pair, d: Pair, s: i128, work: &mut Exact<'_, '_>,
) -> Result<()> {
    let ss = s * s;
    let (start, end) = match fragment {
        DirectedFragment::Segment { start, end } | DirectedFragment::Arc { start, end, .. } => (start, end),
    };
    let [p, q] = [start, end].map(|z| z.map(i128::from));
    let endpoint = Square::integer(ss);
    factors[0] = circle(diff(a, p), d, endpoint, work)?;
    factors[1] = circle(diff(a, q), d, endpoint, work)?;
    match fragment {
        DirectedFragment::Segment { .. } => {
            let v = diff(q, p);
            let w = diff(a, p);
            let slope = dot(v, d);
            factors[2] = linear(dot(v, w), slope);
            factors[3] = linear(dot(v, diff(q, a)), -slope);
            factors[4] = strip(det(v, w), det(v, d), dot(v, v) * ss);
        }
        DirectedFragment::Arc { center, direction, .. } => {
            let o = center.map(i128::from);
            let [u, v, w] = [p, q, a].map(|z| diff(z, o));
            let sign = match direction {
                ArcDirection::Counterclockwise => 1,
                ArcDirection::Clockwise => -1,
            };
            *union = sign * det(u, v) < 0;
            factors[2] = linear(sign * det(u, w), sign * det(u, d));
            factors[3] = linear(sign * det(w, v), sign * det(d, v));
            radial(factors, w, d, dot(u, u), s, work)?;
        }
    }
    Ok(())
}

fn diff(a: Pair, b: Pair) -> Pair { [a[0] - b[0], a[1] - b[1]] }
fn dot(a: Pair, b: Pair) -> i128 { a[0] * b[0] + a[1] * b[1] }
fn det(a: Pair, b: Pair) -> i128 { a[0] * b[1] - a[1] * b[0] }

fn linear(at_zero: i128, slope: i128) -> Factor {
    if slope == 0 { return Factor::Constant(at_zero.cmp(&0)); }
    let root = Parameter::ratio(-at_zero * slope.signum(), slope.abs());
    Factor::Linear { root, rising: slope > 0 }
}

fn strip(height: i128, slope: i128, bound: i128) -> Factor {
    if slope == 0 { return Factor::Constant((height * height).cmp(&bound)); }
    Factor::Convex { n: -height * slope.signum(), d: slope.abs(), square: Square::integer(bound) }
}

// |w+tD|²=ρ。利用 Gram 恒等式，实根判别式为 |D|²ρ−det(D,w)²。
// 点积与行列式绝对值至多 T=8×10¹⁸。ρ 的有理项至多 2T，2T² 在 i128 内。
// 整个根内式可能超过 i128，径向交叉项始终保留为独立系数。
fn circle(w: Pair, d: Pair, radius_squared: Square, work: &mut Exact<'_, '_>) -> Result<Factor> {
    let Square { u, v, r } = radius_squared;
    let length = dot(d, d);
    if length == 0 {
        let sign = work.sign(Square { u: dot(w, w) - u, v: -v, r })?;
        return Ok(Factor::Constant(sign));
    }
    let h = det(d, w);
    let square = Square { u: length * u - h * h, v: length * v, r };
    if work.sign(square)? == Less { return Ok(Factor::Constant(Greater)); }
    Ok(Factor::Convex { n: -dot(d, w), d: length, square })
}

fn sort_occurrences(result: &mut Candidate, work: &mut Exact<'_, '_>) -> Result<()> {
    let mut roots = [Parameter::ratio(0, 1); MAX_EVENTS];
    let mut insert = |id: u8, value: Parameter| -> Result<()> {
        let mut pos = result.len;
        if pos >= MAX_EVENTS { return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)); }
        while pos > 0 && work.compare(value, roots[pos - 1])? == Less {
            roots[pos] = roots[pos - 1];
            result.order[pos] = result.order[pos - 1];
            pos -= 1;
        }
        roots[pos] = value;
        result.order[pos] = id;
        result.len += 1;
        Ok(())
    };
    insert(0, Parameter::ratio(0, 1))?;
    insert(1, Parameter::ratio(1, 1))?;
    for (i, &factor) in result.factors.iter().enumerate() {
        let id = 2 + 2 * i as u8;
        match factor {
            Factor::Constant(_) => {}
            Factor::Linear { root, .. } => insert(id, root)?,
            Factor::Convex { n, d, square } => {
                insert(id, Parameter { n, d, square, branch: -1 })?;
                insert(id + 1, Parameter { n, d, square, branch: 1 })?;
            }
        }
    }
    Ok(())
}
