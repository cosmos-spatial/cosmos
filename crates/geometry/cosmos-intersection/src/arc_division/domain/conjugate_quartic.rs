//! 四个形式换号像的首一有理四次积。

use super::super::invariant;
use cosmos_foundation::Result;
use cosmos_numeric::{
    FieldArithmetic, IntegerSign, RadicalTable, RationalRef, RationalSlot, field_integer,
};

/// 对 t=2Re(c) 或 t=2Re((-i)^b c) 形成 ∏(s−t_εη)。返回降序的四个非首项。
/// 以形式根的平方关系合并共轭对，不依赖实际根的独立性。缺省变量的系数严格为零。
pub(super) fn quartic<'o>(
    image: &RadicalTable<'_>,
    negate: bool,
    roots: &[&RationalRef<'_, '_>],
    [g3, g2, g1, g0]: [RationalSlot<'o>; 4],
    work: &mut [RationalSlot<'_>; 28],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<[RationalRef<'o, 'o>; 4]> {
    if roots.len() > 2 {
        return Err(invariant());
    }
    let cancel = ops.cancel;
    let [
        w,
        x,
        y,
        z,
        d_e,
        xx,
        yy,
        zz,
        a,
        b,
        c,
        aa,
        bb,
        cc,
        q2,
        q3,
        q4,
        scratch0,
        scratch1,
        p0,
        p1,
        p2,
        p3,
        p4,
        p5,
        p6,
        p7,
        p8,
    ] = work;
    let one = field_integer(IntegerSign::Positive, &[1], cancel)?;
    let two = field_integer(IntegerSign::Positive, &[2], cancel)?;
    let four = field_integer(IntegerSign::Positive, &[4], cancel)?;
    let six = field_integer(IntegerSign::Positive, &[6], cancel)?;
    let minus_two = field_integer(IntegerSign::Negative, &[2], cancel)?;
    let minus_eight = field_integer(IntegerSign::Negative, &[8], cancel)?;
    let zero = field_integer(IntegerSign::Zero, &[], cancel)?;
    let scale = if negate { &minus_two } else { &two };
    let mut terms = [None, None, None, None];
    for (mask, slot) in [w, x, y, z].into_iter().enumerate() {
        terms[mask] = Some(if mask < (1 << roots.len()) {
            ops.mul(&image.coefficient(mask, cancel)?, scale, slot.reborrow())?
        } else {
            zero.copy_to(slot.reborrow(), cancel)?
        });
    }
    let [w, x, y, z] = terms.map(|v| v.expect("四个形式系数均已构造"));
    let d = roots.first().copied().unwrap_or(&one);
    let e = roots.get(1).copied().unwrap_or(&one);
    let de = ops.mul(d, e, d_e.reborrow())?;
    let dx2 = weighted_square(&x, d, xx.reborrow(), scratch0, ops)?;
    let ey2 = weighted_square(&y, e, yy.reborrow(), scratch0, ops)?;
    let dez2 = weighted_square(&z, &de, zz.reborrow(), scratch0, ops)?;

    // 令 W=s−w。消去第一根后再消去第二根，得到 W⁴+A W²+B W+C。
    let dxy = ops.add(&dx2, &ey2, scratch0.reborrow())?;
    let sum = ops.add(&dxy, &dez2, scratch1.reborrow())?;
    let a = ops.mul(&minus_two, &sum, a.reborrow())?;
    let xy = ops.mul(&x, &y, scratch0.reborrow())?;
    let xyz = ops.mul(&xy, &z, scratch1.reborrow())?;
    let xyz = ops.mul(&xyz, &de, scratch0.reborrow())?;
    let b = ops.mul(&minus_eight, &xyz, b.reborrow())?;
    let diff = ops.sub(&ey2, &dx2, scratch0.reborrow())?;
    let diff = ops.sub(&diff, &dez2, scratch1.reborrow())?;
    let first = ops.mul(&diff, &diff, aa.reborrow())?;
    let second = ops.mul(&dx2, &dez2, bb.reborrow())?;
    let second = ops.mul(&four, &second, cc.reborrow())?;
    let c = ops.sub(&first, &second, c.reborrow())?;

    let w2 = ops.mul(&w, &w, q2.reborrow())?;
    let w3 = ops.mul(&w2, &w, q3.reborrow())?;
    let w4 = ops.mul(&w2, &w2, q4.reborrow())?;
    let cubic = ops.mul(&four, &w, g3)?.into_negated();
    let six_w2 = ops.mul(&six, &w2, p0.reborrow())?;
    let quadratic = ops.add(&six_w2, &a, g2)?;
    let four_w3 = ops.mul(&four, &w3, p1.reborrow())?;
    let aw = ops.mul(&a, &w, p2.reborrow())?;
    let two_aw = ops.mul(&two, &aw, p3.reborrow())?;
    let linear_part = ops.sub(&b, &four_w3, p4.reborrow())?;
    let linear = ops.sub(&linear_part, &two_aw, g1)?;
    let aw2 = ops.mul(&a, &w2, p5.reborrow())?;
    let bw = ops.mul(&b, &w, p6.reborrow())?;
    let const_partial = ops.add(&w4, &aw2, p7.reborrow())?;
    let partial = ops.sub(&const_partial, &bw, p8.reborrow())?;
    let constant = ops.add(&partial, &c, g0)?;
    Ok([cubic, quadratic, linear, constant])
}

fn weighted_square<'o>(
    n: &RationalRef<'_, '_>,
    weight: &RationalRef<'_, '_>,
    out: RationalSlot<'o>,
    tmp: &mut RationalSlot<'_>,
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<RationalRef<'o, 'o>> {
    let square = ops.mul(n, n, tmp.reborrow())?;
    ops.mul(&square, weight, out)
}
