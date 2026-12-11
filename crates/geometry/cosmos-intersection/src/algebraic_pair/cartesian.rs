use super::{AlgebraicCoordinateFormula, AlgebraicPair, AlgebraicPointFormula};
use cosmos_foundation::Result;
use cosmos_numeric::{RadicalExpression, RadicalWorkspace};
use core::cmp::Ordering;

pub(super) fn line_line(
    w: &mut RadicalWorkspace<'_, '_, '_>,
    [a, b, c]: [usize; 3],
    [d, e, f]: [usize; 3],
) -> Result<AlgebraicPair> {
    let det = determinant(w, [a, b], [d, e])?;
    let x = determinant(w, [c, b], [f, e])?;
    let y = determinant(w, [a, c], [d, f])?;
    let zero = w.integer(0)?;
    let (numerators, denominator) = match w.sign(det)? {
        Ordering::Equal => {
            return Ok(if w.sign(x)? == Ordering::Equal && w.sign(y)? == Ordering::Equal {
                AlgebraicPair::Coincident
            } else {
                AlgebraicPair::Empty
            });
        }
        Ordering::Less => ([w.sub(zero, x)?, w.sub(zero, y)?], w.sub(zero, det)?),
        Ordering::Greater => ([x, y], det),
    };
    Ok(AlgebraicPair::One(point(numerators, [zero; 2], zero, denominator)))
}

pub(super) fn line_circle(
    w: &mut RadicalWorkspace<'_, '_, '_>,
    [a, b, c]: [usize; 3],
    [h, k, rho]: [usize; 3],
) -> Result<AlgebraicPair> {
    // 先构造以 n·n 为正分母的垂足。沿 (−b,a) 的两根使用同一个判别式。
    let squared_norm = dot(w, [a, b], [a, b])?;
    let norm_dot_center = dot(w, [a, b], [h, k])?;
    let height = w.sub(norm_dot_center, c)?;
    let radius_term = w.mul(rho, squared_norm)?;
    let height_squared = w.mul(height, height)?;
    let delta = w.sub(radius_term, height_squared)?;
    let sign = w.sign(delta)?;
    if sign == Ordering::Less {
        return Ok(AlgebraicPair::Empty);
    }
    let x = determinant(w, [h, a], [height, squared_norm])?;
    let y = determinant(w, [k, b], [height, squared_norm])?;
    let zero = w.integer(0)?;
    if sign == Ordering::Equal {
        return Ok(AlgebraicPair::One(point([x, y], [zero; 2], zero, squared_norm)));
    }
    Ok(AlgebraicPair::Two([
        point([x, y], [b, w.sub(zero, a)?], delta, squared_norm),
        point([x, y], [w.sub(zero, b)?, a], delta, squared_norm),
    ]))
}

pub(super) fn circle_circle(
    w: &mut RadicalWorkspace<'_, '_, '_>,
    first @ [h, k, rho]: [usize; 3],
    [p, q, sigma]: [usize; 3],
) -> Result<AlgebraicPair> {
    let dx = w.sub(p, h)?;
    let dy = w.sub(q, k)?;
    let difference = w.sub(rho, sigma)?;
    if w.sign(dx)? == Ordering::Equal && w.sign(dy)? == Ordering::Equal {
        return Ok(if w.sign(difference)? == Ordering::Equal {
            AlgebraicPair::Coincident
        } else {
            AlgebraicPair::Empty
        });
    }
    // 展开等式作差得到异心根轴。根轴和第一圆的实根自动满足第二圆。
    let a = w.add(dx, dx)?;
    let b = w.add(dy, dy)?;
    let sum_x = w.add(p, h)?;
    let sum_y = w.add(q, k)?;
    let height_difference = dot(w, [dx, dy], [sum_x, sum_y])?;
    let c = w.add(height_difference, difference)?;
    line_circle(w, [a, b, c], first)
}

fn point(
    constants: [usize; 2],
    weights: [usize; 2],
    radicand: usize,
    denominator: usize,
) -> AlgebraicPointFormula {
    AlgebraicPointFormula(core::array::from_fn(|axis| AlgebraicCoordinateFormula {
        numerator: RadicalExpression { constant: constants[axis], weight: weights[axis], radicand },
        denominator,
    }))
}

fn dot(
    w: &mut RadicalWorkspace<'_, '_, '_>, [a, b]: [usize; 2], [c, d]: [usize; 2],
) -> Result<usize> {
    let first = w.mul(a, c)?;
    let second = w.mul(b, d)?;
    w.add(first, second)
}

fn determinant(
    w: &mut RadicalWorkspace<'_, '_, '_>, [a, b]: [usize; 2], [c, d]: [usize; 2],
) -> Result<usize> {
    let first = w.mul(a, d)?;
    let second = w.mul(b, c)?;
    w.sub(first, second)
}
