//! 直接包围冻结标量。所有根取真实非负支，底域根不必独立。
use crate::algebraic::{
    AlgebraicCoordinate, AlgebraicRationalView as Rational, AlgebraicScalarPart as Part, AlgebraicScalarView,
};
use crate::error::{rejected, require};
use cosmos_foundation::Result;
use cosmos_numeric::{IntegerSign, dyadic::{DyadicContext, DyadicInterval}};

/// @brief 紧凑凸外扩的 c+n/√d 和凸内缩的 (c+Σwᵢ√rᵢ)/d。
/// @pre 已签发值的正整数分母非零。常数与分子可能为负，不能把最小 i128 直接取反。
pub(super) fn compact<'l>(
    ctx: &DyadicContext<'l, '_>, value: AlgebraicCoordinate,
) -> Result<DyadicInterval<'l>> {
    if let Some((c, n, d)) = value.radical_quotient() {
        let constant = ratio(ctx, i128::from(c), 1)?;
        require(d != 0)?;
        if n == 0 { return Ok(constant); }
        // n/√d = (n/d)√d，无需相乘两个可能很大的整数。
        return ctx.add(&constant, &ctx.mul(&ratio(ctx, n, d)?, &root(ctx, d)?)?);
    }
    let (c, weights, roots, d) = value.radical_sum().ok_or_else(rejected)?;
    let mut sum = ratio(ctx, c, d)?;
    for (weight, r) in weights.into_iter().zip(roots) {
        if weight == 0 { continue; }
        let term = ctx.mul(&ratio(ctx, i128::from(weight), d)?, &root(ctx, r)?)?;
        sum = ctx.add(&sum, &term)?;
    }
    Ok(sum)
}

fn root<'l>(ctx: &DyadicContext<'l, '_>, r: u64) -> Result<DyadicInterval<'l>> {
    require(r != 0)?;
    let digits = [r as u32, (r >> 32) as u32];
    ctx.sqrt_ratio(&digits[..if digits[1] == 0 { 1 } else { 2 }], &[1])
}

fn ratio<'l>(ctx: &DyadicContext<'l, '_>, n: i128, d: u64) -> Result<DyadicInterval<'l>> {
    require(d != 0)?;
    if n == 0 { return Ok(ctx.zero()); }
    let sign = if n < 0 { IntegerSign::Negative } else { IntegerSign::Positive };
    let magnitude = n.unsigned_abs();
    let numerator: [u32; 4] = core::array::from_fn(|i| (magnitude >> (32 * i)) as u32);
    let width = (128 - magnitude.leading_zeros()).div_ceil(32) as usize;
    let denominator = [d as u32, (d >> 32) as u32];
    ctx.ratio(sign, &numerator[..width], &denominator[..if denominator[1] == 0 { 1 } else { 2 }])
}

pub(in crate::publication::measure) fn rational<'l>(ctx: &DyadicContext<'l, '_>, q: Rational<'_>) -> Result<DyadicInterval<'l>> {
    let sign = match q.sign() {
        -1 => IntegerSign::Negative,
        0 => IntegerSign::Zero,
        1 => IntegerSign::Positive,
        _ => return Err(rejected()),
    };
    ctx.ratio(sign, q.numerator_limbs(), q.denominator_limbs())
}

/// @brief 按 (A+B√Δ)/D 逐层包围。只有 D 的正下界尚未分离时才请求整轮重算。
/// @pre 使用已核的正分母及实外根。Δ 外包可因相消跨零，真值已知非负。
/// @complexity 每个系数表至多四项。工作位数和实际输入位长决定每次算术成本。
pub(super) fn expanded<'l>(
    ctx: &DyadicContext<'l, '_>, value: AlgebraicScalarView<'_>,
) -> Result<Option<DyadicInterval<'l>>> {
    let count = value.source_root_count();
    require(count <= 2)?;
    let mut roots = [ctx.zero(), ctx.zero()];
    for (index, slot) in roots.iter_mut().enumerate().take(count) {
        let r = value.source_radicand(index).ok_or_else(rejected)?;
        require(r.sign() > 0)?;
        *slot = ctx.sqrt_ratio(r.numerator_limbs(), r.denominator_limbs())?;
    }
    let coefficient = |part| -> Result<DyadicInterval<'l>> {
        let mut sum = ctx.zero();
        for mask in 0..(1usize << count) {
            let q = value.coefficient(part, mask).ok_or_else(rejected)?;
            if q.sign() == 0 { continue; }
            let mut term = rational(ctx, q)?;
            for (index, root) in roots.iter().enumerate().take(count) {
                if mask & (1 << index) != 0 { term = ctx.mul(&term, root)?; }
            }
            sum = ctx.add(&sum, &term)?;
        }
        Ok(sum)
    };
    let d = coefficient(Part::Denominator)?;
    let Some(inverse) = reciprocal(ctx, &d)? else { return Ok(None); };
    let delta = ctx.intersect_nonnegative(coefficient(Part::Radicand)?, None)?;
    let radical = ctx.mul(&coefficient(Part::Weight)?, &ctx.sqrt(&delta)?)?;
    let numerator = ctx.add(&coefficient(Part::Constant)?, &radical)?;
    Ok(Some(ctx.mul(&numerator, &inverse)?))
}

pub(in crate::publication::measure) fn reciprocal<'l>(
    ctx: &DyadicContext<'l, '_>, d: &DyadicInterval<'l>,
) -> Result<Option<DyadicInterval<'l>>> {
    require(matches!(d.upper().0, IntegerSign::Positive))?;
    if !matches!(d.lower().0, IntegerSign::Positive) { return Ok(None); }
    Ok(Some(ctx.div_positive(&ctx.unsigned(1)?, d)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmos_foundation::CancellationToken;
    use cosmos_runtime::ResourceLedger;

    #[test]
    fn refine_until_a_positive_denominator_can_be_inverted() -> Result<()> {
        let ledger = ResourceLedger::new(0, 0, 65536, 65536)?;
        {
            // 真值 D = 2^-100。粗格下界为零，细格恰可分离。
            let coarse = DyadicContext::new(64, &ledger, CancellationToken::empty());
            let d = coarse.ratio(IntegerSign::Positive, &[1], &[0, 0, 0, 16])?;
            assert!(reciprocal(&coarse, &d)?.is_none());
            let fine = DyadicContext::new(128, &ledger, CancellationToken::empty());
            let d = fine.ratio(IntegerSign::Positive, &[1], &[0, 0, 0, 16])?;
            let one = fine.mul(&d, &reciprocal(&fine, &d)?.unwrap())?;
            assert!(matches!((one.lower().0, one.upper().0), (IntegerSign::Positive, IntegerSign::Positive)));
            assert_eq!(one.lower().1, fine.unsigned(1)?.lower().1);
            assert_eq!(one.upper().1, one.lower().1);
            let lowest = ratio(&fine, i128::MIN, 1)?;
            assert_eq!(lowest.lower().1, lowest.upper().1);
            assert!(matches!((lowest.lower().0, lowest.upper().0), (IntegerSign::Negative, IntegerSign::Negative)));
            assert_eq!(lowest.lower().1, &[0, 0, 0, 0, 0, 0, 0, 1 << 31]);
        }
        ledger.seal()
    }
}
