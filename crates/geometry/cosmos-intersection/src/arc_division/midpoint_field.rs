//! 从同域的复乘结果构造非负横坐标及对应纵坐标。

use super::{complex_table::ComplexTable, invariant};
use crate::{
    ExactCoordinate, ExactPoint,
    point_formula::{encode_radical, zero},
};
use cosmos_foundation::Result;
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign, QuadraticBranch, QuadraticRoot, RationalRef,
    RationalSlot, field_integer, quadratic_main_sqrt,
};

/// W=p+iq。实部根方程为 x²=(ρ+p)/2。W 有理时准许新的根基，
/// W 无理时主根须在原共同域，随后按共轭求 q/(2x)。
pub(super) fn from_product<'o>(
    product: &ComplexTable<'_>,
    radius: &RationalRef<'_, '_>,
    basis: Option<&RationalRef<'_, '_>>,
    output: [[RationalSlot<'o>; 2]; 2],
    values: &mut [RationalSlot<'_>; 16],
    sqrt: &mut [RationalSlot<'_>; 10],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<Option<ExactPoint<'o>>> {
    let cancel = ops.cancel;
    let p = product.re.coefficient(0, cancel)?;
    let q = product.im.coefficient(0, cancel)?;
    let two = field_integer(IntegerSign::Positive, &[2], cancel)?;
    let [sum, z, tail @ ..] = values;
    let sum = ops.add(radius, &p, sum.reborrow())?;
    let z = ops.div(&sum, &two, z.reborrow())?;
    if let Some(d) = basis {
        let pr = product.re.coefficient(1, cancel)?;
        let qr = product.im.coefficient(1, cancel)?;
        if !zero(&pr) || !zero(&qr) {
            let [zr, cx, sx, rest @ ..] = tail;
            let zr = ops.div(&pr, &two, zr.reborrow())?;
            let mut work = FieldStorage {
                slots: sqrt.each_mut().map(RationalSlot::reborrow),
                arithmetic: ops.workspace.reborrow(),
            };
            let ans = quadratic_main_sqrt(
                d,
                &z,
                &zr,
                [cx.reborrow(), sx.reborrow()],
                &mut work,
                cancel,
            )?;
            let (r, s) = match ans {
                QuadraticRoot::InField { rational, radical } => (rational, radical),
                QuadraticRoot::OutsideField => return Ok(None),
                QuadraticRoot::NoRealRoot => return Err(invariant()),
            };
            return in_field(&r, &s, [&q, &qr], d, &two, output, rest, ops).map(Some);
        }
    }
    rational_product(&z, &q, radius, &two, output, tail, ops).map(Some)
}

fn in_field<'o>(
    r: &RationalRef<'_, '_>,
    s: &RationalRef<'_, '_>,
    [q, qr]: [&RationalRef<'_, '_>; 2],
    d: &RationalRef<'_, '_>,
    two: &RationalRef<'_, '_>,
    [[cx, sx], [cy, sy]]: [[RationalSlot<'o>; 2]; 2],
    [rr, ss, dss, norm, divisor, ds, a, b, num, coeff, sq]: &mut [RationalSlot<'_>; 11],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<ExactPoint<'o>> {
    let cancel = ops.cancel;
    let r2 = ops.mul(r, r, rr.reborrow())?;
    let s2 = ops.mul(s, s, ss.reborrow())?;
    let root_square = ops.mul(&s2, d, dss.reborrow())?;
    let norm = ops.sub(&r2, &root_square, norm.reborrow())?;
    if zero(&norm) {
        return Err(invariant());
    }
    let denominator = ops.mul(two, &norm, divisor.reborrow())?;
    let ds = ops.mul(d, s, ds.reborrow())?;
    let q0 = ops.mul(q, r, a.reborrow())?;
    let q1 = ops.mul(qr, &ds, b.reborrow())?;
    let constant = ops.sub(&q0, &q1, num.reborrow())?;
    let cy = ops.div(&constant, &denominator, cy)?;
    let q0 = ops.mul(qr, r, a.reborrow())?;
    let q1 = ops.mul(q, s, b.reborrow())?;
    let radical = ops.sub(&q0, &q1, num.reborrow())?;
    let ry = ops.div(&radical, &denominator, coeff.reborrow())?;
    Ok(ExactPoint {
        x: ExactCoordinate {
            center: r.copy_to(cx, cancel)?,
            radical: encode_radical(d, s, sx, sq.reborrow(), ops)?,
        },
        y: ExactCoordinate {
            center: cy,
            radical: encode_radical(d, &ry, sy, sq.reborrow(), ops)?,
        },
    })
}

fn rational_product<'o>(
    z: &RationalRef<'_, '_>,
    q: &RationalRef<'_, '_>,
    radius: &RationalRef<'_, '_>,
    two: &RationalRef<'_, '_>,
    [[cx, rx], [cy, ry]]: [[RationalSlot<'o>; 2]; 2],
    [root, divisor, coefficient, sq, ..]: &mut [RationalSlot<'_>; 14],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<ExactPoint<'o>> {
    let cancel = ops.cancel;
    let z0 = field_integer(IntegerSign::Zero, &[], cancel)?;
    if zero(z) {
        let y = match ops.sqrt(radius, root.reborrow())? {
            Some(value) => ExactCoordinate {
                center: value.copy_to(cy, cancel)?,
                radical: None,
            },
            None => ExactCoordinate {
                center: z0.copy_to(cy, cancel)?,
                radical: Some((QuadraticBranch::Positive, radius.copy_to(ry, cancel)?)),
            },
        };
        return Ok(ExactPoint {
            x: ExactCoordinate {
                center: z0.copy_to(cx, cancel)?,
                radical: None,
            },
            y,
        });
    }
    if !matches!(z.numerator().sign(), IntegerSign::Positive) {
        return Err(invariant());
    }
    if let Some(x) = ops.sqrt(z, root.reborrow())? {
        let denom = ops.mul(two, &x, divisor.reborrow())?;
        return Ok(ExactPoint {
            x: ExactCoordinate {
                center: x.copy_to(cx, cancel)?,
                radical: None,
            },
            y: ExactCoordinate {
                center: ops.div(q, &denom, cy)?,
                radical: None,
            },
        });
    }
    let denom = ops.mul(two, z, divisor.reborrow())?;
    let scale = ops.div(q, &denom, coefficient.reborrow())?;
    Ok(ExactPoint {
        x: ExactCoordinate {
            center: z0.copy_to(cx, cancel)?,
            radical: Some((QuadraticBranch::Positive, z.copy_to(rx, cancel)?)),
        },
        y: ExactCoordinate {
            center: z0.copy_to(cy, cancel)?,
            radical: encode_radical(z, &scale, ry, sq.reborrow(), ops)?,
        },
    })
}
