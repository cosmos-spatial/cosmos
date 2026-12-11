use cosmos_foundation::Result;
use cosmos_intersection::{QuadraticInputLimbs, RationalInputLimbs};
use cosmos_numeric::{IntegerSign, QuadraticBranch, dyadic::{DyadicContext, DyadicInterval}};

use crate::error::require;

pub(super) type Vector<'l> = [DyadicInterval<'l>; 2];

pub(super) fn rational<'l>(ctx: &DyadicContext<'l, '_>, r: RationalInputLimbs<'_>) -> Result<DyadicInterval<'l>> {
    ctx.ratio(r.sign, r.numerator, r.denominator)
}

pub(super) fn rational_point<'l>(ctx: &DyadicContext<'l, '_>, [x, y]: [RationalInputLimbs<'_>; 2]) -> Result<Vector<'l>> {
    Ok([rational(ctx, x)?, rational(ctx, y)?])
}

/// 二次端点各坐标从冻结幅值直接包围。两个端点可以在不同二次域。
/// 中心与根项分别向外舍入，保留全精度符号，有效区间不会裁掉相消后的真坐标。
pub(super) fn point<'l>(ctx: &DyadicContext<'l, '_>, [x, y]: [QuadraticInputLimbs<'_>; 2]) -> Result<Vector<'l>> {
    let coordinate = |q: QuadraticInputLimbs<'_>| {
        let a = rational(ctx, q.center)?;
        let Some((branch, b)) = q.radical else { return Ok(a); };
        let root = positive_root(ctx, b)?;
        match branch {
            QuadraticBranch::Negative => ctx.sub(&a, &root),
            QuadraticBranch::Positive => ctx.add(&a, &root),
        }
    };
    Ok([coordinate(x)?, coordinate(y)?])
}

pub(super) fn positive_root<'l>(
    ctx: &DyadicContext<'l, '_>, value: RationalInputLimbs<'_>,
) -> Result<DyadicInterval<'l>> {
    require(matches!(value.sign, IntegerSign::Positive))?;
    ctx.sqrt_ratio(value.numerator, value.denominator)
}

pub(super) fn difference<'l>(ctx: &DyadicContext<'l, '_>, a: &Vector<'l>, b: &Vector<'l>) -> Result<Vector<'l>> {
    Ok([ctx.sub(&a[0], &b[0])?, ctx.sub(&a[1], &b[1])?])
}

pub(super) fn determinant<'l>(ctx: &DyadicContext<'l, '_>, a: &Vector<'l>, b: &Vector<'l>) -> Result<DyadicInterval<'l>> {
    ctx.sub(&ctx.mul(&a[0], &b[1])?, &ctx.mul(&a[1], &b[0])?)
}

pub(super) fn dot<'l>(ctx: &DyadicContext<'l, '_>, a: &Vector<'l>, b: &Vector<'l>) -> Result<DyadicInterval<'l>> {
    ctx.add(&ctx.mul(&a[0], &b[0])?, &ctx.mul(&a[1], &b[1])?)
}

pub(super) fn norm<'l>(ctx: &DyadicContext<'l, '_>, delta: &Vector<'l>) -> Result<DyadicInterval<'l>> {
    ctx.sqrt(&ctx.add(&ctx.square(&delta[0])?, &ctx.square(&delta[1])?)?)
}
