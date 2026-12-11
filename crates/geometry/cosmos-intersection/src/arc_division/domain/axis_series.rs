//! 由四列降阶稀疏项写出轴覆盖，不物化稠密幂或卷积。

use super::super::{invariant, short};
use super::orbit::scale_two;
use crate::{overlap_preflight::observe, point_formula::zero};
use cosmos_foundation::Result;
use cosmos_numeric::{
    FieldArithmetic, FieldCell, IntegerSign, RadicalTable, RationalRef, RationalSlot,
    field_integer, natural_from_canonical_limbs, natural_shl_capacity, same_rational, shl_natural,
};
use cosmos_polynomial::Polynomial;

pub(super) fn radius_power(
    radius: &RationalRef<'_, '_>,
    b: usize,
    value: &mut FieldCell<'_>,
    tmp: &mut RationalSlot<'_>,
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<()> {
    value.assign(radius, ops.cancel)?;
    for bit in (0..usize::BITS - 1 - b.leading_zeros()).rev() {
        let r = value.value(ops.cancel)?;
        let next = ops.mul(&r, &r, tmp.reborrow())?;
        value.assign(&next, ops.cancel)?;
        if b & (1 << bit) != 0 {
            let next = ops.mul(&value.value(ops.cancel)?, radius, tmp.reborrow())?;
            value.assign(&next, ops.cancel)?;
        }
    }
    Ok(())
}

/// 写入一个或两个真实共轭像的覆盖。常数列为 S_b−A，单变元列为
/// S_2b−2A·S_b+A²−B²D+2ρ^b。形式掩码 D 含全部重复根因子。
pub(super) fn emit_orbit(
    out: &mut Polynomial<'_>,
    b: usize,
    radius: &RationalRef<'_, '_>,
    r: &RationalRef<'_, '_>,
    image: &RadicalTable<'_>,
    negate: bool,
    roots: &[&RationalRef<'_, '_>],
    mask: usize,
    [a, a2, b2, product, partial, constant, linear, series @ ..]: &mut [RationalSlot<'_>; 17],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<()> {
    let cancel = ops.cancel;
    let leading = field_integer(IntegerSign::Positive, &[1], cancel)?;
    let two = scale_two(false, cancel)?;
    let factor = scale_two(negate, cancel)?;
    let a = ops.mul(&image.coefficient(0, cancel)?, &factor, a.reborrow())?;
    out.clear(cancel)?;
    if mask == 0 {
        out.set(0, &a.into_negated(), cancel)?;
        add_series(out, b, &leading, radius, series, ops)?;
    } else {
        let rr;
        let d = match (roots, mask) {
            ([d, ..], 1) => *d,
            ([_, e], 2) => *e,
            ([d, e], 3) => {
                rr = ops.mul(d, e, product.reborrow())?;
                &rr
            }
            _ => return Err(invariant()),
        };
        let coeff = image.coefficient(mask, cancel)?;
        let four = field_integer(IntegerSign::Positive, &[4], cancel)?;
        let square = ops.mul(&coeff, &coeff, b2.reborrow())?;
        let weighted = ops.mul(&square, d, partial.reborrow())?;
        let b2d = ops.mul(&weighted, &four, b2.reborrow())?;
        let a2 = ops.mul(&a, &a, a2.reborrow())?;
        let diff = ops.sub(&a2, &b2d, partial.reborrow())?;
        let twice_r = ops.mul(&two, r, product.reborrow())?;
        let constant = ops.add(&diff, &twice_r, constant.reborrow())?;
        let linear = ops.mul(&a, &two, linear.reborrow())?.into_negated();
        out.set(0, &constant, cancel)?;
        add_series(out, 2 * b, &leading, radius, series, ops)?;
        if !zero(&linear) {
            add_series(out, b, &linear, radius, series, ops)?;
        }
    }
    Ok(())
}

/// G(S_b) 的四列等倍角展开。每列从实际 2^n 开始单调降阶，每项只做常数次有理运算。
/// @complexity O(b) 次系数更新，常数有理暂存，唯一稠密区是本轴的 4b+1 个输出。
pub(super) fn emit(
    poly: &mut Polynomial<'_>,
    b: usize,
    radius: &RationalRef<'_, '_>,
    r: &RationalRef<'_, '_>,
    [g3, g2, g1, g0]: [&RationalRef<'_, '_>; 4],
    [a, c, constant, p, q, s, t, series @ ..]: &mut [RationalSlot<'_>; 17],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<()> {
    let cancel = ops.cancel;
    let one = field_integer(IntegerSign::Positive, &[1], cancel)?;
    let two = field_integer(IntegerSign::Positive, &[2], cancel)?;
    let three = field_integer(IntegerSign::Positive, &[3], cancel)?;
    let four = field_integer(IntegerSign::Positive, &[4], cancel)?;
    let six = field_integer(IntegerSign::Positive, &[6], cancel)?;
    let four_r = ops.mul(&four, r, p.reborrow())?;
    let a = ops.add(g2, &four_r, a.reborrow())?;
    let three_r = ops.mul(&three, r, p.reborrow())?;
    let mixed = ops.mul(&three_r, g3, q.reborrow())?;
    let c = ops.add(g1, &mixed, c.reborrow())?;
    let r2 = ops.mul(r, r, p.reborrow())?;
    let six_r2 = ops.mul(&six, &r2, q.reborrow())?;
    let two_r = ops.mul(&two, r, s.reborrow())?;
    let weighted = ops.mul(&two_r, g2, t.reborrow())?;
    let partial = ops.add(g0, &weighted, p.reborrow())?;
    let constant = ops.add(&partial, &six_r2, constant.reborrow())?;
    poly.clear(cancel)?;
    poly.set(0, &constant, cancel)?;
    // 系数次数界已经由 4b+1 计划证明，此处各倍率均可表示。
    for (degree, weight) in [(4 * b, &one), (3 * b, g3), (2 * b, &a), (b, &c)] {
        if !zero(weight) {
            add_series(poly, degree, weight, radius, series, ops)?;
        }
    }
    if poly.len(cancel)? != 4 * b + 1 {
        return Err(invariant());
    }
    Ok(())
}

fn add_series(
    out: &mut Polynomial<'_>,
    n: usize,
    multiplier: &RationalRef<'_, '_>,
    radius: &RationalRef<'_, '_>,
    [head, cell, product, sum, num1, num2, num3, den1, den2, next]: &mut [RationalSlot<'_>; 10],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<()> {
    let cancel = ops.cancel;
    let shift = u64::try_from(n).map_err(|_| short())?;
    let unit = natural_from_canonical_limbs(&[1], cancel)?;
    let cap = natural_shl_capacity(&unit, shift)?;
    let data = shl_natural(&unit, shift, head.numerator, &cap, cancel)?;
    let head = field_integer(IntegerSign::Positive, data.limbs(), cancel)?;
    let mut coefficient = FieldCell::new(cell.reborrow());
    coefficient.assign(&head, cancel)?;
    let four = field_integer(IntegerSign::Positive, &[4], cancel)?;
    let one = field_integer(IntegerSign::Positive, &[1], cancel)?;
    let unscaled = same_rational(multiplier, &one, cancel)?;
    for j in 0..=n / 2 {
        observe(cancel)?;
        let degree = n - 2 * j;
        let current = coefficient.value(cancel)?;
        let existing = out.coefficient(degree, cancel)?;
        let scaled;
        let contribution = if unscaled {
            &current
        } else {
            scaled = ops.mul(&current, multiplier, product.reborrow())?;
            &scaled
        };
        let total = ops.add(&existing, contribution, sum.reborrow())?;
        out.set(degree, &total, cancel)?;
        if degree < 2 {
            break;
        }

        // 相邻项比值为 -ρ·degree·(degree−1) / [4(j+1)(n−j−1)]。
        // 索引使用机器整数，乘积通过真实有理算术避免机器字乘法溢出。
        let constants = [degree, degree - 1, j + 1, n - j - 1].map(word_pair);
        let [d, e, a, b] = constants.each_ref().map(|w| {
            field_integer(
                IntegerSign::Positive,
                if w[1] == 0 { &w[..1] } else { &w[..] },
                cancel,
            )
        });
        let first = ops.mul(&d?, &e?, num1.reborrow())?;
        let weighted = ops.mul(&first, radius, num2.reborrow())?;
        let numerator = ops.mul(&current, &weighted, num3.reborrow())?;
        let second = ops.mul(&a?, &b?, den1.reborrow())?;
        let denominator = ops.mul(&four, &second, den2.reborrow())?;
        let value = ops
            .div(&numerator, &denominator, next.reborrow())?
            .into_negated();
        coefficient.assign(&value, cancel)?;
    }
    Ok(())
}

fn word_pair(value: usize) -> [u32; 2] {
    let n = value as u64;
    [n as u32, (n >> 32) as u32]
}
