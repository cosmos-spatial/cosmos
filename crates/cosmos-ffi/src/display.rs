//! 派生显示近似。原精确对象不可写，圆弧仍按解析圆及真扫掠绘制。
use crate::{
    abi::{ARC_CCW, ARC_CW, SEGMENT},
    status::{COORDINATE, INTERNAL, Result, kernel},
    views::scalar::{Coefficient, algebraic},
};
use cosmos_api::{
    AlgebraicMetricExpression, AlgebraicNearestPoints, AlgebraicRationalView, AlgebraicScalarPart,
    ArcDirection, QuadraticBranch, bridge::{self, ExactEdge, GridScalar},
};

#[repr(C)]
pub(crate) struct Edge {
    pub coordinates: [[f64; 2]; 2],
    pub center: [f64; 2],
    pub radius: f64,
    pub kind: u32,
    pub sweep: u32,
}

#[repr(C)]
pub(crate) struct Pair {
    pub squared_distance: f64,
    pub left: [f64; 2],
    pub right: [f64; 2],
}

pub(crate) fn edge(source: &ExactEdge<'_>, outer: u64) -> Result<Edge> {
    let coordinates = source.coordinates.map(|point| point.map(approximate));
    if !coordinates.iter().flatten().all(|v| v.is_finite()) { return Err(COORDINATE); }
    let Some((direction, radius)) = source.arc else {
        return Ok(Edge { coordinates, center: [0.0; 2], radius: 0.0, kind: SEGMENT, sweep: 0 });
    };
    let kind = if matches!(direction, ArcDirection::Counterclockwise) { ARC_CCW } else { ARC_CW };
    let [h, k, _] = source.carrier.ok_or(INTERNAL)?;
    let center = [h, k].map(approximate);
    let radius = approximate(radius);
    if !center.iter().all(|v| v.is_finite()) || !radius.is_finite() || radius <= 0.0 {
        return Err(COORDINATE);
    }
    let sweep = if bridge::exact_circle(source, outer).map_err(kernel)? {
        3
    } else {
        sweep(source, coordinates, center, outer)?
    };
    Ok(Edge { coordinates, center, radius, kind, sweep })
}

/// 与 CAM 解析弧显示一致，在显示角近重合时转用真端点，而非把近重合折叠成整圆。
fn sweep(source: &ExactEdge<'_>, ends: [[f64; 2]; 2], center: [f64; 2], outer: u64) -> Result<u32> {
    let radial = ends.map(|[x, y]| [x - center[0], y - center[1]]);
    let radii = radial.map(|[x, y]| x.hypot(y));
    let [r, s] = radii;
    let scale = ends.into_iter().flatten().chain(center).map(f64::abs).fold(0.0, f64::max);
    let resolution = 32.0 * f64::EPSILON * scale;
    let min_radius = r.min(s);
    if !r.is_finite() || !s.is_finite() || min_radius <= resolution.max(f64::MIN_POSITIVE.sqrt())
        || r.max(s) >= f64::MAX.sqrt() / 4.0 || (r - s).abs() > resolution.max(1e-8 * r.max(s))
    {
        return Err(COORDINATE);
    }
    let [[ax, ay], [bx, by]] = std::array::from_fn(|i| radial[i].map(|x| x / radii[i]));
    let dot = ax * bx + ay * by;
    let cross = ax * by - ay * bx;
    if dot <= 0.0 || cross.abs() > 1e-8 + 4.0 * resolution / min_radius {
        return Ok(0);
    }
    let axes = if (ax + bx).abs() >= (ay + by).abs() { [0, 1] } else { [1, 0] };
    let major = bridge::preview_sweep(source, axes, outer).map_err(kernel)?;
    Ok(if major { 2 } else { 1 })
}

pub(crate) fn pair(distance: &AlgebraicNearestPoints, values: &mut Vec<f64>) -> Result<Pair> {
    use AlgebraicMetricExpression::*;
    let squared = distance.squared_distance();
    for index in 0..distance.expression_count() {
        let read = |id: u32| values.get(id as usize).copied().ok_or(INTERNAL);
        let value = match squared.expression(index).ok_or(INTERNAL)? {
            Rational(r) => approximate_rational(r),
            Add(a, b) => read(a)? + read(b)?,
            Subtract(a, b) => read(a)? - read(b)?,
            Multiply(a, b) => read(a)? * read(b)?,
            Sqrt(a) => read(a)?.sqrt(),
        };
        values.push(value);
    }
    let eval = |root: cosmos_api::AlgebraicMetricScalar<'_>| {
        let [n, d] = root.expression_roots().map(|id| values[id as usize]);
        // DAG 的内部节点没有除法。只检查参与输出的根，阻止有限量除以无穷
        // 被误读为可显示的零，也不拒绝与输出无关的中间节点。
        finite_ratio(n, d).ok_or(COORDINATE)
    };
    let [lx, ly] = distance.left();
    let [rx, ry] = distance.right();
    Ok(Pair { squared_distance: eval(squared)?.max(0.0), left: [eval(lx)?, eval(ly)?], right: [eval(rx)?, eval(ry)?] })
}

fn approximate(value: GridScalar<'_>) -> f64 {
    match value {
        GridScalar::Integer(v) => v as f64,
        GridScalar::Quadratic(v) => {
            let center = approximate_coefficient(&Coefficient::borrowed(v.center));
            match v.radical {
                Some((branch, root)) => {
                    let term = approximate_coefficient(&Coefficient::borrowed(root)).sqrt();
                    if matches!(branch, QuadraticBranch::Negative) { center - term } else { center + term }
                }
                None => center,
            }
        }
        GridScalar::Compact(v) => {
            if let Some((a, b, root)) = v.radical_quotient() {
                return a as f64 + b as f64 / (root as f64).sqrt();
            }
            if let Some((a, [b, c], [r, s], d)) = v.radical_sum() {
                return (a as f64 + b as f64 * (r as f64).sqrt() + c as f64 * (s as f64).sqrt()) / d as f64;
            }
            f64::NAN
        }
        GridScalar::General(v) => general(v).unwrap_or(f64::NAN),
    }
}

fn general(value: cosmos_api::AlgebraicScalarView<'_>) -> Option<f64> {
    let count = value.source_root_count();
    let mut roots = [0.0; 12];
    let roots = roots.get_mut(..count)?;
    for (i, root) in roots.iter_mut().enumerate() {
        let value = approximate_rational(value.source_radicand(i)?);
        *root = if value.is_finite() && value > 0.0 { value.sqrt() } else { f64::NAN };
    }
    let sum = |part| {
        let mut sum = 0.0;
        for mask in 0..1usize << roots.len() {
            let coefficient = value.coefficient(part, mask)?;
            if coefficient.sign() == 0 { continue; }
            let mut term = approximate_rational(coefficient);
            for (i, root) in roots.iter().enumerate() {
                if mask & (1 << i) != 0 { term *= root; }
            }
            if !term.is_finite() { return None; }
            sum += term;
        }
        sum.is_finite().then_some(sum)
    };
    let a = sum(AlgebraicScalarPart::Constant)?;
    let b = sum(AlgebraicScalarPart::Weight)?;
    let radicand = sum(AlgebraicScalarPart::Radicand)?;
    if radicand < 0.0 { return None; }
    finite_ratio(a + b * radicand.sqrt(), sum(AlgebraicScalarPart::Denominator)?)
}

fn finite_ratio(numerator: f64, denominator: f64) -> Option<f64> {
    if !numerator.is_finite() || !denominator.is_finite() || denominator <= 0.0 {
        return None;
    }
    let value = numerator / denominator;
    value.is_finite().then_some(value)
}

fn approximate_rational(value: AlgebraicRationalView<'_>) -> f64 {
    approximate_coefficient(&Coefficient::borrowed(algebraic(value)))
}

fn approximate_coefficient(value: &Coefficient<'_>) -> f64 {
    if value.sign == 0 { return 0.0; }
    fn leading(limbs: &[u32]) -> (f64, i64) {
        let offset = limbs.len().saturating_sub(3);
        let top = limbs[offset..].iter().rev().fold(0.0, |n, &word| n * 4_294_967_296.0 + f64::from(word));
        (top, offset as i64 * 32)
    }
    let [n, d] = value.words();
    let (n, p) = leading(n);
    let (d, q) = leading(d);
    f64::from(value.sign) * (n / d) * 2.0f64.powi((p - q).clamp(i32::MIN as i64, i32::MAX as i64) as i32)
}
