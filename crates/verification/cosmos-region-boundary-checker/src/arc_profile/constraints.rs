//! 直接在三个真实位置计算目标约束。这里不调用生产端的图迭代与系数展开。

use crate::error::{rejected, require};
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;
use cosmos_region_boundary::arc_profile::{Candidate, Chart, CircularSource, Form, Query, Root};
use cosmos_support_checker::DirectedFragment;
use cosmos_region_boundary::ClearanceSupport;

type V = [i128; 2];

/// @brief 由原始径向量独立恢复图数、方向和终点，逐项核对六式。
/// @post 未核对的候选系数和向量不参与算术。图号越界或任意字段不符即拒绝。
/// @complexity 每图三个定点。只用 i128，按 P0 坐标与 u32 半径阈值有固定上界。
pub(super) fn verify(query: Query, index: u8, c: &Candidate) -> Result<()> {
    let (o, chart) = expected_chart(query.source(), index)?;
    require(c.chart == chart)?;
    let (u, w) = (chart.u, chart.w);
    // 0、1、−1 映到 O+U、O+W、O−W，后两处清分母各乘 2。
    // 每个原始残差的根项都是常数，插值后仅在 a 和 c 各保留一份。
    let [v, plus, minus] = [add(o, u), add(o, w), sub(o, w)].map(|point| sample(query, point));
    require(c.union == v.union)?;
    for (i, &actual) in c.forms.iter().enumerate() {
        let expected = Form {
            a: plus.z[i] + minus.z[i] - v.z[i],
            b: (plus.z[i] - minus.z[i]) / 2,
            c: v.z[i], h: v.weight[i], r: v.r,
        };
        require((plus.z[i] - minus.z[i]) % 2 == 0 && actual == expected)?;
    }
    Ok(())
}

/// 从已验证的原弧直接取象限。与迭代构图独立，供空目标行程和单对复用。
pub(crate) fn expected_chart(source: CircularSource, index: u8) -> Result<(V, Chart)> {
    let (o, p, end, s) = match source {
        CircularSource::Arc(DirectedFragment::Arc { start, end, center, direction }) => {
            let o = center.map(i128::from);
            let [p, q] = [start, end].map(|a| sub(a.map(i128::from), o));
            (o, p, Some(q), orientation(direction))
        }
        CircularSource::Traversal(path) => {
            let o = [path.center.x(), path.center.y()].map(i128::from);
            let p = sub([path.start.x(), path.start.y()].map(i128::from), o);
            require(norm(p) > 0)?;
            (o, p, None, orientation(path.direction))
        }
        _ => return Err(rejected()),
    };
    let count = if let Some(q) = end {
        let (x, y) = (dot(p, q), s * cross(p, q));
        if x >= 0 && y > 0 { 1 } else if x < 0 && y >= 0 { 2 }
            else if x <= 0 && y < 0 { 3 } else { 4 }
    } else {
        4
    };
    require(index < count)?;
    let last = index + 1 == count;
    let [a, b] = p;
    let axes = [[a, b], [-s*b, s*a], [-a, -b], [s*b, -s*a], [a, b]];
    let (u, w) = (axes[index as usize], axes[index as usize + 1]);
    let limit = if let (true, Some(q)) = (last, end) {
        let n = s * cross(u, q);
        let d = dot(q, q) + dot(u, q);
        require(n > 0 && n <= d)?;
        Root::ratio(n as u64, d as u64)
    } else {
        Root::ratio(1, 1)
    };
    Ok((o, Chart { u, w, limit, last }))
}

pub(crate) fn endpoints(source: CircularSource) -> Result<[super::ArcClearanceParameter; 2]> {
    use cosmos_region_boundary::arc_profile::source_chart;
    use super::ArcClearanceParameter;
    for i in 0..4 {
        let c = source_chart(source, i)?;
        require(c == expected_chart(source, i)?.1)?;
        if c.last {
            return Ok([
                ArcClearanceParameter { chart: 0, root: Root::ratio(0, 1) },
                ArcClearanceParameter { chart: i, root: c.limit },
            ]);
        }
    }
    Err(rejected())
}

struct Sample {
    z: [i128; 6],
    weight: [i128; 6],
    r: i128,
    union: bool,
}

// 延拓取样点不再限于输入窗。坐标差至多 4×10⁹，平方和至多 32×10¹⁸。
// 直接计算两端圆、投影或弧向、上界和下界的残差，根项作为独立系数保留。
fn sample(query: Query, point: V) -> Sample {
    let s = i128::from(query.threshold());
    let ss = s * s;
    let distance = |p| norm(sub(point, p)) - ss;
    let fragment = match query.target() {
        ClearanceSupport::Point(p) => {
            let z = [p.x(), p.y()].map(i128::from);
            return Sample {
                z: [1, 1, 1, 1, distance(z), 1], weight: [0; 6], r: 1, union: false,
            };
        }
        ClearanceSupport::Circle { center, through } => {
            let z = [center.x(), center.y()].map(i128::from);
            let x = [through.x(), through.y()].map(i128::from);
            let r = norm(sub(z, x));
            let radial = distance(z) - r;
            let (inner, h) = if r < ss { (1, 0) } else { (radial, 2 * s) };
            return Sample {
                z: [1, 1, 1, 1, radial, inner], weight: [0, 0, 0, 0, -2 * s, h], r, union: false,
            };
        }
        ClearanceSupport::Fragment(f) => f,
    };
    match fragment {
        DirectedFragment::Segment { start, end } => {
            let [a, b] = [start, end].map(|p| p.map(i128::from));
            let v = sub(b, a);
            let t = dot(sub(point, a), v);
            let h = cross(sub(point, a), sub(a, b));
            let r = norm(v);
            Sample {
                z: [distance(a), distance(b), t, r - t, h, h],
                weight: [0, 0, 0, 0, -s, s], r, union: false,
            }
        }
        DirectedFragment::Arc { start, end, center, direction } => {
            let [a, b, o] = [start, end, center].map(|p| p.map(i128::from));
            let [u, v, w] = [a, b, point].map(|p| sub(p, o));
            let r = norm(v);
            let radial = norm(w) - r - ss;
            let (inner, h) = if r < ss { (1, 0) } else { (radial, 2 * s) };
            let k = orientation(direction);
            Sample {
                z: [distance(a), distance(b), -k * cross(w, u), k * cross(w, v), radial, inner],
                weight: [0, 0, 0, 0, -2 * s, h], r, union: k * cross(v, u) > 0,
            }
        }
    }
}

fn orientation(d: ArcDirection) -> i128 {
    match d { ArcDirection::Counterclockwise => 1, ArcDirection::Clockwise => -1 }
}

fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1]] }
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1]] }
fn dot(a: V, b: V) -> i128 { a[0] * b[0] + a[1] * b[1] }
fn cross(a: V, b: V) -> i128 { a[0] * b[1] - a[1] * b[0] }
fn norm(v: V) -> i128 { dot(v, v) }
