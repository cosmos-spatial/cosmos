//! 把各行程点上的已验最近特征转换为可比较的平方距离表达式。

use super::{Measure, arithmetic::Arithmetic};
use crate::{ClearanceFootKind::{self, *}, ClearanceSupport as S};
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_support_checker::DirectedFragment::{Arc, Segment};

/// 到源点的距离平方为 (a−√b)/(q D²)。b 缺省时恒为零。q 始终为正。
pub(super) struct Metric<N> {
    pub a: N,
    pub b: Option<N>,
    pub q: i128,
}

impl<N> Metric<N> {
    fn polynomial(a: N, q: i128) -> Self { Self { a, b: None, q } }
}

fn invalid() -> Error { Error::new(ErrorCode::ContractMismatch) }

/// @brief 以 X=DP 和固定的 D² 恢复每个真点距离，不读取量化足点。
/// @pre 两侧使用相同正分母 D，已验非退化支撑。阈值已按物理范围分流。
/// @post 双端只在已知等距时用起点求值。圆心处整族使用半径平方。
/// @complexity 相对平移 10 行，模平方 14 行，径向式额外 15 行，至多 39 行。
pub(super) fn build<A: Arithmetic>(
    w: &mut A, xy: [A::N; 2], d: A::N, dd: A::N, measure: Measure,
) -> Result<Metric<A::N>> {
    let (target, kind) = match measure {
        Measure::Threshold(n) => {
            let n = i128::from(n);
            let square = n.checked_mul(n).ok_or_else(invalid)?;
            return Ok(Metric::polynomial(w.scale(dd, square)?, 1));
        }
        Measure::HalfNanometers(h) => {
            // (h/2)² = h² D²/(4D²)。h < 12×10⁹，h² < 2^68，保留奇数半格。
            let h = i128::try_from(h).map_err(|_| invalid())?;
            let square = h.checked_mul(h).ok_or_else(invalid)?;
            return Ok(Metric::polynomial(w.scale(dd, square)?, 4));
        }
        Measure::Target(target, kind) => (target, kind),
    };
    let (o, other) = geometry(target, kind)?;
    let mut shift = |i: usize| {
        let origin = w.scale(d, i128::from(o[i]))?;
        w.sub(xy[i], origin)
    };
    let (x, y) = (shift(0)?, shift(1)?);
    let norm = |w: &mut A| {
        let xx = w.square(x)?;
        let yy = w.square(y)?;
        w.add(xx, yy)
    };
    let Some(b) = other else { return Ok(Metric::polynomial(norm(w)?, 1)); };
    let v = [0,1].map(|i| i128::from(b[i]) - i128::from(o[i]));
    let q = v[0]*v[0] + v[1]*v[1];
    if !(1..=8_000_000_000_000_000_000).contains(&q) { return Err(invalid()); }
    if kind == SegmentInterior {
        let xv = w.scale(x, v[1])?;
        let yu = w.scale(y, v[0])?;
        let cross = w.sub(xv, yu)?;
        return Ok(Metric::polynomial(w.square(cross)?, q));
    }
    let radius = w.scale(dd, q)?;
    if kind == WholeSupport { return Ok(Metric::polynomial(radius, 1)); }
    let m = norm(w)?;
    let a = w.add(m, radius)?;
    let product = w.mul(m, radius)?;
    let b = w.scale(product, 4)?;
    Ok(Metric { a, b: Some(b), q: 1 })
}

type P = [i32; 2];

// 参考点及可选的向量终点。原端点身份和圆心位置都来自原始支撑。
fn geometry(target: S, kind: ClearanceFootKind) -> Result<(P, Option<P>)> {
    match (target, kind) {
        (S::Point(p), Point) => Ok(([p.x(), p.y()], None)),
        (S::Fragment(Segment { start, .. }), Start)
        | (S::Fragment(Arc { start, .. }), Start | BothEndpoints) => Ok((start, None)),
        (S::Fragment(Segment { end, .. } | Arc { end, .. }), End) => Ok((end, None)),
        (S::Fragment(Segment { start, end }), SegmentInterior) => Ok((start, Some(end))),
        (S::Fragment(Arc { center, start, .. }), Radial | WholeSupport) => Ok((center, Some(start))),
        (S::Circle { center, through }, Radial | WholeSupport) => {
            Ok(([center.x(), center.y()], Some([through.x(), through.y()])))
        }
        _ => Err(invalid()),
    }
}
