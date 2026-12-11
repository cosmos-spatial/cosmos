//! 两点有理参数的精确仿射内分。

use crate::{
    ExactCoordinate, ExactPoint, PointInput, PointInterpolation,
    overlap_preflight::observe,
    point_components::decompose,
    point_formula::{dot, encode_radical, same_point, zero},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign, QuadraticBranch, QuadraticRef, RationalRef,
    RationalSlot, compare_natural, field_integer, same_rational,
};
use core::cmp::Ordering;

/// 计算 (1−t)P+tQ，t 属于闭区间 [0,1]，输入点分别经过共同域检查。
/// 端点和重复点直接复制规范值。内部比例下，两个异域非有理点返回 OutsideDomain。
/// 兼容域按正有理比例换基，根项精确消去时形成有理坐标。返回精确点不建立载体。
/// K 为最大规范分量位长，保守 O(K³) 位时间和 O(K) 位初始化独占暂存。
/// 容量、非法参数、非法点和取消保持独立失败，成功输出只借调用方幅值。
pub fn interpolate_point_pair<'o>(
    [p, q]: [PointInput<'_, '_, '_>; 2],
    t: &RationalRef<'_, '_>,
    output: [[RationalSlot<'o>; 2]; 2],
    storage: &mut FieldStorage<'_, 10>,
    cancel: CancellationToken<'_>,
) -> Result<PointInterpolation<'o>> {
    observe(cancel)?;
    let comparison = compare_natural(t.numerator().magnitude(), t.denominator(), cancel)?;
    if matches!(t.numerator().sign(), IntegerSign::Negative) || comparison == Ordering::Greater {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    let [
        p_factor,
        q_factor,
        ratio,
        scale,
        complement,
        rebased,
        a,
        b,
        term,
        square,
    ] = &mut storage.slots;
    let mut ops = FieldArithmetic {
        workspace: &mut storage.arithmetic,
        cancel,
    };
    let first = decompose(p, p_factor.reborrow(), ratio.reborrow(), &mut ops)?;
    let second = decompose(q, q_factor.reborrow(), ratio.reborrow(), &mut ops)?;
    if zero(t) || same_point(p, q, cancel)? {
        return clone_point(p, output, cancel);
    }
    if comparison == Ordering::Equal {
        return clone_point(q, output, cancel);
    }
    let one = field_integer(IntegerSign::Positive, &[1], cancel)?;
    let mut rebase = None;
    if let (Some(d), Some(e)) = (first.radicand, second.radicand)
        && !same_rational(d, e, cancel)?
    {
        let Some(k) = ops.rebase(e, d, scale.reborrow(), ratio.reborrow())? else {
            return Ok(PointInterpolation::OutsideDomain);
        };
        rebase = Some(k);
    }
    let left = ops.sub(&one, t, complement.reborrow())?;
    let common = first.radicand.or(second.radicand);
    let mut axis = |i: usize, [center_out, radical_out]: [RationalSlot<'o>; 2]| {
        let center = dot(
            [&left, t],
            [first.center[i], second.center[i]],
            center_out,
            [a, b],
            &mut ops,
        )?;
        let mut radical = None;
        if let Some(d) = common {
            let original = &second.coefficients[i];
            let scaled;
            let right = if let Some(k) = &rebase {
                scaled = ops.mul(original, k, rebased.reborrow())?;
                &scaled
            } else {
                original
            };
            let coeff = dot(
                [&left, t],
                [&first.coefficients[i], right],
                term.reborrow(),
                [a, b],
                &mut ops,
            )?;
            radical = encode_radical(d, &coeff, radical_out, square.reborrow(), &mut ops)?;
        }
        Ok(ExactCoordinate { center, radical })
    };
    let [x, y] = output;
    Ok(PointInterpolation::InDomain(ExactPoint {
        x: axis(0, x)?,
        y: axis(1, y)?,
    }))
}

fn clone_point<'o>(
    point: PointInput<'_, '_, '_>,
    output: [[RationalSlot<'o>; 2]; 2],
    cancel: CancellationToken<'_>,
) -> Result<PointInterpolation<'o>> {
    Ok(PointInterpolation::InDomain(copy_point(
        point, output, cancel,
    )?))
}

pub(crate) fn copy_point<'o>(
    point: PointInput<'_, '_, '_>,
    [x, y]: [[RationalSlot<'o>; 2]; 2],
    cancel: CancellationToken<'_>,
) -> Result<ExactPoint<'o>> {
    fn axis<'o>(
        v: &QuadraticRef<'_, '_, '_>,
        [c, b]: [RationalSlot<'o>; 2],
        cancel: CancellationToken<'_>,
    ) -> Result<ExactCoordinate<'o>> {
        let center = v.center().copy_to(c, cancel)?;
        let radical = if let Some(d) = v.radicand() {
            let branch = if matches!(v.sign(), IntegerSign::Positive) {
                QuadraticBranch::Positive
            } else {
                QuadraticBranch::Negative
            };
            Some((branch, d.copy_to(b, cancel)?))
        } else {
            None
        };
        Ok(ExactCoordinate { center, radical })
    }
    Ok(ExactPoint {
        x: axis(point.x, x, cancel)?,
        y: axis(point.y, y, cancel)?,
    })
}
