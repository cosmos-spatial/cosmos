//! 低次因子居中恢复所需的精确模数界与纯素数幂检查。

use core::cmp::Ordering;
use crate::{Polynomial, Workspace, dense::{observe, one, positive_word, short}, prime::Prime};
use cosmos_foundation::Result;
use cosmos_numeric::{
    FieldArithmetic, IntegerSign, RationalRef, RationalSlot, compare_natural,
    div_rem_natural, field_integer, natural_div_rem_capacity, natural_from_canonical_limbs,
};

/// 取最小 M=p^k>2B，B=4(1+max|Q_i|)^2。返回 k 并把 M 留在 meta[1]。
pub(crate) fn choose_modulus(
    q: &Polynomial<'_>, p: Prime, meta: &mut Polynomial<'_>, ws: &mut Workspace<'_, '_>,
) -> Result<usize> {
    let cancel = ws.cancel;
    let p_word = [p.0];
    let p_value = positive_word(&p_word, cancel)?;
    let [pad, square, bound, next, ..] = &mut ws.storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
    let bound = twice_bound(q, pad, square, bound, &mut ops)?;
    let mut k = 1usize;
    meta.set(1, &p_value, cancel)?;
    loop {
        let m = meta.coefficient(1, cancel)?;
        if compare_natural(m.numerator().magnitude(), bound.numerator().magnitude(), cancel)? == Ordering::Greater {
            return Ok(k);
        }
        let product = ops.mul(&m, &p_value, next.reborrow())?;
        meta.set(1, &product, cancel)?;
        k = k.checked_add(1).ok_or_else(short)?;
    }
}

/// 核对记录中的 M 为 p 的正整数次幂，且严格超过 2B。p 已确证为素数。
/// 逐次用单字 p 取商余，非零余量立即拒绝。商每次缩小，工作宽度按给定 M 检查，
/// 纯幂检查至多 O(L²) 字原语，L 为给定 M 的字数；自然数商余逐段观察取消。
pub(crate) fn check_modulus(
    q: &Polynomial<'_>, p: Prime, m: &RationalRef<'_, '_>, ws: &mut Workspace<'_, '_>,
) -> Result<bool> {
    let cancel = ws.cancel;
    if m.denominator().limbs() != [1] || !matches!(m.numerator().sign(), IntegerSign::Positive) {
        return Ok(false);
    }
    let m = m.numerator().magnitude();
    let [a, b, r, ..] = &mut ws.storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
    let bound = twice_bound(q, a, b, r, &mut ops)?;
    if compare_natural(m, bound.numerator().magnitude(), cancel)? != Ordering::Greater {
        return Ok(false);
    }

    let p_word = [p.0];
    let divisor = natural_from_canonical_limbs(&p_word, cancel)?;
    let (mut current, mut next) = (&mut *a.numerator, &mut *b.numerator);
    let mut len = m.limbs().len();
    if current.len() < len || next.len() < len {
        return Err(short());
    }
    for (out, input) in current[..len].chunks_mut(256).zip(m.limbs().chunks(256)) {
        observe(cancel)?;
        out.copy_from_slice(input);
    }
    while current[..len] != [1] {
        let n = natural_from_canonical_limbs(&current[..len], cancel)?;
        let (qc, rc) = natural_div_rem_capacity(&n, &divisor)?;
        let (quotient, remainder) = div_rem_natural(&n, &divisor, next, r.numerator, &qc, &rc, cancel)?;
        if !remainder.limbs().is_empty() {
            return Ok(false);
        }
        len = quotient.limbs().len();
        core::mem::swap(&mut current, &mut next);
    }
    Ok(true)
}

// 最高幅值探测与精确上界共用，生产的模数选择不参与检查。
fn twice_bound<'a>(
    q: &Polynomial<'_>, pad: &mut RationalSlot<'_>, square: &mut RationalSlot<'_>,
    output: &'a mut RationalSlot<'_>, ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<RationalRef<'a, 'a>> {
    let cancel = ops.cancel;
    let mut argmax = 0;
    for i in 1..q.len(cancel)? {
        let x = q.coefficient(i, cancel)?;
        let y = q.coefficient(argmax, cancel)?;
        if compare_natural(x.numerator().magnitude(), y.numerator().magnitude(), cancel)? == Ordering::Greater {
            argmax = i;
        }
    }
    let max = q.coefficient(argmax, cancel)?;
    let a = field_integer(IntegerSign::Positive, max.numerator().magnitude().limbs(), cancel)?;
    let pad = ops.add(&a, &one(cancel)?, pad.reborrow())?;
    let square = ops.mul(&pad, &pad, square.reborrow())?;
    ops.mul(&square, &positive_word(&[8], cancel)?, output.reborrow())
}
