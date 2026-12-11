//! 两点的确切有理直线与共轭直线否定依据。

use crate::{
    PointComponents, PointInput, RationalLineInput, TwoPointLine,
    carrier_values::normalize_line,
    overlap_preflight::observe,
    point_components::decompose,
    point_formula::{dot, same_point, zero},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{FieldArithmetic, FieldStorage, RationalSlot, same_rational};

/// 先核两个点的共同坐标域，再分类重合、唯一有理直线及数学超域。
/// 否定返回所选非有理点唯一的共轭直线，另一点不在其上。结果可从原点回核。
/// 规范方程以首个非零法向分量为一。每次数值槽按实际位宽受检，输入不变。
/// K 为最大分量位长，保守 O(K³) 位时间、O(K) 位独占暂存，无分配或共享可写状态。
pub fn line_through_two_points<'o>(
    [p, q]: [PointInput<'_, '_, '_>; 2],
    output: [RationalSlot<'o>; 3],
    storage: &mut FieldStorage<'_, 8>,
    cancel: CancellationToken<'_>,
) -> Result<TwoPointLine<'o>> {
    observe(cancel)?;
    let [pf, qf, ratio, a, b, c, p0, p1] = &mut storage.slots;
    let mut ops = FieldArithmetic {
        workspace: &mut storage.arithmetic,
        cancel,
    };
    let x = decompose(p, pf.reborrow(), ratio.reborrow(), &mut ops)?;
    let y = decompose(q, qf.reborrow(), ratio.reborrow(), &mut ops)?;
    if same_point(p, q, cancel)? {
        return Ok(TwoPointLine::RepeatedPoint);
    }
    let (first, second) = if x.radicand.is_some() || y.radicand.is_none() {
        (&x, &y)
    } else {
        (&y, &x)
    };
    let [a, b] = if first.radicand.is_some() {
        let [vx, vy] = &first.coefficients;
        [
            vy.copy_to(a.reborrow(), cancel)?,
            vx.negated(cancel)?.copy_to(b.reborrow(), cancel)?,
        ]
    } else {
        [
            ops.sub(x.center[1], y.center[1], a.reborrow())?,
            ops.sub(y.center[0], x.center[0], b.reborrow())?,
        ]
    };
    let c = dot([&a, &b], first.center, c.reborrow(), [p0, p1], &mut ops)?.into_negated();
    let line = normalize_line(&a, &b, &c, output, &mut ops)?;
    let carrier = line.as_input();
    let [mut sum, mut e0, mut e1] = [ratio.reborrow(), p0.reborrow(), p1.reborrow()];
    if !contains(first, carrier, [&mut sum, &mut e0, &mut e1], &mut ops)? {
        return Err(invariant());
    }
    if contains(second, carrier, [&mut sum, &mut e0, &mut e1], &mut ops)? {
        return Ok(TwoPointLine::InDomain(line));
    }
    if first.radicand.is_none() {
        return Err(invariant());
    }
    Ok(TwoPointLine::OutsideDomain {
        conjugate_line: line,
    })
}

/// 对所给否定方程重验两点、非零法向、其中一个非有理点的完整关联及另一点的非关联。
/// 该检验只验证局部数值关系。短区、非法点和取消保留原错误，O(K³) 时间和 O(K) 位暂存。
pub fn verify_two_point_line_denial(
    [p, q]: [PointInput<'_, '_, '_>; 2],
    witness: RationalLineInput<'_, '_, '_>,
    storage: &mut FieldStorage<'_, 6>,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    observe(cancel)?;
    let [pf, qf, ratio, sum, a, b] = &mut storage.slots;
    let mut ops = FieldArithmetic {
        workspace: &mut storage.arithmetic,
        cancel,
    };
    let first = decompose(p, pf.reborrow(), ratio.reborrow(), &mut ops)?;
    let second = decompose(q, qf.reborrow(), ratio.reborrow(), &mut ops)?;
    if zero(witness.a) && zero(witness.b) || same_point(p, q, cancel)? {
        return Ok(false);
    }
    let left = contains(&first, witness, [sum, a, b], &mut ops)?;
    let right = contains(&second, witness, [sum, a, b], &mut ops)?;
    Ok((left && !right && first.radicand.is_some())
        || (right && !left && second.radicand.is_some()))
}

fn contains(
    point: &PointComponents<'_, '_, '_, '_>,
    line: RationalLineInput<'_, '_, '_>,
    [sum, p, q]: [&mut RationalSlot<'_>; 3],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<bool> {
    let normal = [line.a, line.b];
    let term = dot(normal, point.center, sum.reborrow(), [p, q], ops)?;
    if !same_rational(&term, &line.c.negated(ops.cancel)?, ops.cancel)? {
        return Ok(false);
    }
    if point.radicand.is_none() {
        return Ok(true);
    }
    let [vx, vy] = &point.coefficients;
    Ok(zero(&dot(normal, [vx, vy], sum.reborrow(), [p, q], ops)?))
}

fn invariant() -> Error {
    Error::new(ErrorCode::InternalInvariantViolation)
}
