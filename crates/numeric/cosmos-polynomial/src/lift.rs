//! 低次数 Hensel 提升与整数居中恢复。

use core::cmp::Ordering;
use crate::{
    Polynomial, Workspace, dense::{one, positive_word}, modular::residue, prime::Prime,
    seed::Seed, square_free::invariant,
};
use cosmos_foundation::Result;
use cosmos_numeric::{FieldArithmetic, NaturalRef, RationalRef, compare_natural};

pub(crate) fn seed_polynomial(seed: Seed, f: &mut Polynomial<'_>, ws: &Workspace<'_, '_>) -> Result<()> {
    let cancel = ws.cancel;
    f.clear(cancel)?;
    f.set(0, &positive_word(&[seed.c], cancel)?, cancel)?;
    if seed.degree == 2 {
        f.set(1, &positive_word(&[seed.b], cancel)?, cancel)?;
    }
    f.set(seed.degree, &one(cancel)?, cancel)
}

/// 对指定一次或不可约二次种子提升到 p^k。每级用 Horner 取得 Q mod(f_m,mp)。
/// 修正 h=(R/m)q₀⁻¹ mod f₀，使 f_(mp)=f_m+m·h。仅保留常数个宽系数。
/// O(k·deg(Q)) 次宽系数算术，所有中间量的存储上界由工作字宽及固定小表决定。
pub(crate) fn lift(
    q: &Polynomial<'_>, seed: Seed, p: Prime, k: usize, inverse: [u32; 2], f: &mut Polynomial<'_>,
    [moduli, r, next]: [&mut Polynomial<'_>; 3], ws: &mut Workspace<'_, '_>,
) -> Result<()> {
    let cancel = ws.cancel;
    seed_polynomial(seed, f, ws)?;
    let prime_words = [p.0];
    let prime = positive_word(&prime_words, cancel)?;
    moduli.clear(cancel)?;
    moduli.set(0, &prime, cancel)?;
    for j in 1..k {
        let previous = (j - 1) & 1;
        let current = j & 1;
        {
            let m = moduli.coefficient(previous, cancel)?;
            let [tmp, ..] = &mut ws.storage.slots;
            let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
            let product = ops.mul(&m, &prime, tmp.reborrow())?;
            moduli.set(current, &product, cancel)?;
        }
        let m = moduli.coefficient(previous, cancel)?;
        let mp = moduli.coefficient(current, cancel)?;
        horner(q, f, mp.numerator().magnitude(), r, next, ws)?;
        let mut e = [0, 0];
        let [tmp, product, sum, ..] = &mut ws.storage.slots;
        let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
        for (i, digit) in e.iter_mut().take(seed.degree).enumerate() {
            let ratio = ops.div(&r.coefficient(i, cancel)?, &m, tmp.reborrow())?;
            if ratio.denominator().limbs() != [1] {
                return Err(invariant());
            }
            *digit = p.coeff(&ratio, cancel)?;
        }
        let h = seed.mul(e, inverse, p);
        for (i, digit) in h.iter().take(seed.degree).enumerate() {
            let digit = [*digit];
            let increment = ops.mul(&m, &positive_word(&digit, cancel)?, product.reborrow())?;
            let value = ops.add(&f.coefficient(i, cancel)?, &increment, sum.reborrow())?;
            f.set(i, &value, cancel)?;
        }
    }
    Ok(())
}

fn horner(
    source: &Polynomial<'_>, f: &Polynomial<'_>, modulus: &NaturalRef<'_>,
    r: &mut Polynomial<'_>, next: &mut Polynomial<'_>, ws: &mut Workspace<'_, '_>,
) -> Result<()> {
    let cancel = ws.cancel;
    let degree = f.len(cancel)? - 1;
    let [a, term, diff, quotient, rem, ..] = &mut ws.storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
    r.clear(cancel)?;
    next.clear(cancel)?;
    for i in (0..source.len(cancel)?).rev() {
        let top = r.coefficient(degree - 1, cancel)?;
        let c = residue(&source.coefficient(i, cancel)?, modulus, quotient, a, cancel)?;
        for j in 0..degree {
            let from_shift = if j == 0 { &c } else { &r.coefficient(j - 1, cancel)? };
            let prod = ops.mul(&top, &f.coefficient(j, cancel)?, term.reborrow())?;
            let value = ops.sub(from_shift, &prod, diff.reborrow())?;
            next.set(j, &residue(&value, modulus, quotient, rem, cancel)?, cancel)?;
        }
        r.copy_from(next, cancel)?;
    }
    Ok(())
}

pub(crate) fn center_into(
    source: &RationalRef<'_, '_>, modulus: &RationalRef<'_, '_>,
    out: &mut Polynomial<'_>, index: usize, ws: &mut Workspace<'_, '_>,
) -> Result<()> {
    let cancel = ws.cancel;
    let [twice, value, ..] = &mut ws.storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
    let doubled = ops.add(source, source, twice.reborrow())?;
    if compare_natural(doubled.numerator().magnitude(), modulus.numerator().magnitude(), cancel)? == Ordering::Greater {
        out.set(index, &ops.sub(source, modulus, value.reborrow())?, cancel)
    } else {
        out.set(index, source, cancel)
    }
}