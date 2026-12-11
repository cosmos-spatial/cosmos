//! 分离准确平方距离的有理分量和根项系数。

use crate::{
    PointComponents, RationalCircleInput,
    point_formula::{dot, zero},
};
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_numeric::{
    FieldArithmetic, IntegerSign, RationalRef, RationalSlot, field_integer, same_rational,
};

/// 给已知有理偏移 u 直接求 ||u+v√d||² 的两分量。T0/T1 顺序复用。
/// d 为点的正非平方根内数，有理点只形成常数项。时间 O(K³)，独占暂存 O(K) 位。
pub(super) fn squared_parts<'o>(
    point: &PointComponents<'_, '_, '_, '_>,
    u: [&RationalRef<'_, '_>; 2],
    [constant, radical]: [RationalSlot<'o>; 2],
    [a, b, sum, vsum, weighted]: [&mut RationalSlot<'_>; 5],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<[RationalRef<'o, 'o>; 2]> {
    let Some(d) = point.radicand else {
        let zero = field_integer(IntegerSign::Zero, &[], ops.cancel)?;
        return Ok([dot(u, u, constant, [a, b], ops)?, zero]);
    };
    let [vx, vy] = &point.coefficients;
    let v = [vx, vy];
    let uv = dot(u, v, sum.reborrow(), [a, b], ops)?;
    let two = field_integer(IntegerSign::Positive, &[2], ops.cancel)?;
    let r1 = ops.mul(&uv, &two, radical)?;
    let uu = dot(u, u, sum.reborrow(), [a, b], ops)?;
    let vv = dot(v, v, vsum.reborrow(), [a, b], ops)?;
    let dvv = ops.mul(d, &vv, weighted.reborrow())?;
    Ok([ops.add(&uu, &dvv, constant)?, r1])
}

pub(crate) fn shifted<'o>(
    point: &PointComponents<'_, '_, '_, '_>,
    center: [&RationalRef<'_, '_>; 2],
    [constant, radical]: [RationalSlot<'o>; 2],
    [x, y, a, b, sum, vsum, weighted]: [&mut RationalSlot<'_>; 7],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<[RationalRef<'o, 'o>; 2]> {
    let u = ops.sub(point.center[0], center[0], x.reborrow())?;
    let v = ops.sub(point.center[1], center[1], y.reborrow())?;
    squared_parts(
        point,
        [&u, &v],
        [constant, radical],
        [a, b, sum, vsum, weighted],
        ops,
    )
}

pub(super) fn verify_circle_points(
    points: &[PointComponents<'_, '_, '_, '_>],
    circle: RationalCircleInput<'_, '_, '_>,
    [r0, r1, x, y, a, b, sum, vsum, weighted]: &mut [RationalSlot<'_>; 9],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<()> {
    if !matches!(
        circle.radius_squared.numerator().sign(),
        IntegerSign::Positive
    ) {
        return Err(invariant());
    }
    for p in points {
        let [n, v] = shifted(
            p,
            [circle.h, circle.k],
            [r0.reborrow(), r1.reborrow()],
            [x, y, a, b, sum, vsum, weighted],
            ops,
        )?;
        if !zero(&v) || !same_rational(&n, circle.radius_squared, ops.cancel)? {
            return Err(invariant());
        }
    }
    Ok(())
}

pub(super) fn invariant() -> Error {
    Error::new(ErrorCode::InternalInvariantViolation)
}
