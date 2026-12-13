//! 从源的两个端点还原多项式。只检查候选，不调用生产侧的分解和排序。

use crate::error::{rejected, require};
use core::cmp::Ordering::{self, Greater, Less};
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;
use cosmos_region_boundary::segment_profile::{Candidate, Exact, Factor, Parameter, Query, Square};
use cosmos_support_checker::DirectedFragment;
use cosmos_region_boundary::ClearanceSupport;

type Vector = [i128; 2];

/// @brief 核对每个固定槽代表的几何约束、根数和完整根式。
/// @pre 有效查询，s²≤8×10¹⁸。所有算术由原输入产生，不对未核验的候选字段做算术。
/// @post 候选不符返回 CandidateRejected。取消和数值失败保留原义。
/// @complexity 六个固定约束，借用本次独占的比较区，O(1) 时间和额外空间。
pub(super) fn check(
    query: Query, candidate: &Candidate, work: &mut Exact<'_, '_>,
) -> Result<()> {
    let path = query.path().map(|p| [i128::from(p.x()), i128::from(p.y())]);
    let s = i128::from(query.threshold());
    let f = &candidate.factors;
    let fragment = match query.target() {
        ClearanceSupport::Fragment(f) => f,
        ClearanceSupport::Point(point) => {
            unrestricted(candidate)?;
            let z = [point.x(), point.y()].map(i128::from);
            distance(path, z, s * s, 0, 0, f[4], work)?;
            return constant(f[5], Greater);
        }
        ClearanceSupport::Circle { center, through } => {
            unrestricted(candidate)?;
            let z = [center.x(), center.y()].map(i128::from);
            let a = [through.x(), through.y()].map(i128::from);
            return check_radial(path, z, norm(relative(a, z)), s, f, work);
        }
    };
    let (start, end) = match fragment {
        DirectedFragment::Segment { start, end } => {
            require(!candidate.union)?;
            let [a, b] = [start, end].map(|p| p.map(i128::from));
            let forward = relative(b, a);
            let backward = relative(a, b);
            line(f[2], samples(path, a, forward))?;
            line(f[3], samples(path, b, backward))?;
            let [h0, h1] = samples(path, a, normal(forward));
            let slope = h1 - h0;
            let bound = norm(forward) * (s * s);
            if slope == 0 {
                constant(f[4], (h0 * h0).cmp(&bound))?;
            } else {
                // 两条有向高度界相距 2s|v|，斜率为负时反转分支。
                let center = if slope < 0 { h0 } else { -h0 };
                convex(f[4], center, slope.abs(), Square::integer(bound))?;
            }
            constant(f[5], Greater)?;
            (start, end)
        }
        DirectedFragment::Arc { start, end, center, direction } => {
            let o = center.map(i128::from);
            // 反向交换弧端和对应的约束槽，再统一检查逆时针扇域。
            let (first, last, left, right) = match direction {
                ArcDirection::Clockwise => (end, start, 3, 2),
                ArcDirection::Counterclockwise => (start, end, 2, 3),
            };
            let a = relative(first.map(i128::from), o);
            let b = relative(last.map(i128::from), o);
            let n = normal(a);
            require(candidate.union == (n[0] * b[0] + n[1] * b[1] < 0))?;
            line(f[left], samples(path, o, n))?;
            line(f[right], samples(path, o, [b[1], -b[0]]))?;

            check_radial(path, o, norm(b), s, f, work)?;
            (start, end)
        }
    };
    distance(path, start.map(i128::from), s * s, 0, 0, f[0], work)?;
    distance(path, end.map(i128::from), s * s, 0, 0, f[1], work)
}

fn unrestricted(c: &Candidate) -> Result<()> {
    require(!c.union)?;
    for &slot in &c.factors[..4] { constant(slot, Greater)?; }
    Ok(())
}

fn check_radial(
    path: [Vector; 2], o: Vector, r: i128, s: i128, f: &[Factor; 6], work: &mut Exact<'_, '_>,
) -> Result<()> {
    let sum = r + s * s;
    distance(path, o, sum, -2 * s, r, f[4], work)?;
    if r < s * s { constant(f[5], Greater) }
    else { distance(path, o, sum, 2 * s, r, f[5], work) }
}

fn relative(p: Vector, origin: Vector) -> Vector { [p[0] - origin[0], p[1] - origin[1]] }
fn normal(v: Vector) -> Vector { [-v[1], v[0]] }
fn norm([x, y]: Vector) -> i128 { x * x + y * y }

fn samples(path: [Vector; 2], origin: Vector, axis: Vector) -> [i128; 2] {
    path.map(|p| {
        let [x, y] = relative(p, origin);
        x * axis[0] + y * axis[1]
    })
}

fn line(factor: Factor, [a, b]: [i128; 2]) -> Result<()> {
    if a == b { return constant(factor, a.cmp(&0)); }
    let Factor::Linear { root, rising } = factor else { return Err(rejected()); };
    let n = if b > a { -a } else { a };
    require(rising == (b > a) && root == Parameter::ratio(n, (b - a).abs()))
}

// 检查 |P(t)−z|²−offset+weight√r。通过两端残差和二次项恢复一次项。
// b²≤L|A−z|²，所以 b²−Lc ∈ [−T²,2T²]，T=8×10¹⁸；各乘积也在 i128 内。
fn distance(
    [a, b]: [Vector; 2], z: Vector, offset: i128, weight: i128, r: i128,
    actual: Factor, work: &mut Exact<'_, '_>,
) -> Result<()> {
    let length = norm(relative(b, a));
    let c = norm(relative(a, z)) - offset;
    if length == 0 {
        return constant(actual, work.sign(Square { u: c, v: weight, r })?);
    }
    let at_one = norm(relative(b, z)) - offset;
    let twice = at_one - c - length;
    require(twice % 2 == 0)?;
    let half = twice / 2;
    let square = Square { u: half * half - length * c, v: -length * weight, r };
    if work.sign(square)? == Less {
        constant(actual, Greater)
    } else {
        convex(actual, -half, length, square)
    }
}

fn constant(actual: Factor, sign: Ordering) -> Result<()> {
    require(matches!(actual, Factor::Constant(value) if value == sign))
}

fn convex(actual: Factor, n: i128, d: i128, square: Square) -> Result<()> {
    let Factor::Convex { n: offset, d: scale, square: value } = actual else { return Err(rejected()); };
    require(offset == n && scale == d && value == square)
}
