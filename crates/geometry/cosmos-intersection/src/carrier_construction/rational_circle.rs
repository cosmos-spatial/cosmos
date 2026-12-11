//! 三个有理点的固定二乘二圆心方程，不构建带证据的消元表。

use crate::{
    ExactCircle,
    point_formula::{dot, zero},
};
use cosmos_foundation::Result;
use cosmos_numeric::{FieldArithmetic, IntegerSign, RationalRef, RationalSlot, field_integer};

/// 以首点为原点，使用两条有理垂直平分条件求圆心偏移。
/// 行列式为零时保留全部输出槽，供原三点的完整矛盾行求值。
pub(super) fn rational_circle<'o>(
    [p, q, r]: [[&RationalRef<'_, '_>; 2]; 3],
    output: &mut Option<[RationalSlot<'o>; 3]>,
    [x, y, u, v, a, b, delta, bound, p2, q2, nx, ny, ux, uy, ..]: &mut [RationalSlot<'_>; 18],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<Option<ExactCircle<'o>>> {
    let dx = ops.sub(q[0], p[0], x.reborrow())?;
    let dy = ops.sub(q[1], p[1], y.reborrow())?;
    let ex = ops.sub(r[0], p[0], u.reborrow())?;
    let ey = ops.sub(r[1], p[1], v.reborrow())?;
    let first = ops.mul(&dx, &ey, a.reborrow())?;
    let second = ops.mul(&dy, &ex, b.reborrow())?;
    let determinant = ops.sub(&first, &second, delta.reborrow())?;
    if zero(&determinant) {
        return Ok(None);
    }
    let two = field_integer(IntegerSign::Positive, &[2], ops.cancel)?;
    let divisor = ops.mul(&two, &determinant, bound.reborrow())?;
    let s2 = dot([&dx, &dy], [&dx, &dy], p2.reborrow(), [a, b], ops)?;
    let t2 = dot([&ex, &ey], [&ex, &ey], q2.reborrow(), [a, b], ops)?;
    let first = ops.mul(&s2, &ey, a.reborrow())?;
    let second = ops.mul(&dy, &t2, b.reborrow())?;
    let x = ops.sub(&first, &second, nx.reborrow())?;
    let first = ops.mul(&dx, &t2, a.reborrow())?;
    let second = ops.mul(&s2, &ex, b.reborrow())?;
    let y = ops.sub(&first, &second, ny.reborrow())?;
    let u = ops.div(&x, &divisor, ux.reborrow())?;
    let v = ops.div(&y, &divisor, uy.reborrow())?;
    let [h, k, rho] = output.take().expect("快速构造在写出前只访问一次输出");
    Ok(Some(ExactCircle {
        coefficients: [
            ops.add(p[0], &u, h)?,
            ops.add(p[1], &v, k)?,
            dot([&u, &v], [&u, &v], rho, [a, b], ops)?,
        ],
    }))
}
