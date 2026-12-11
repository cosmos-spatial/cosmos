//! 合数模环的规范系数与首一约简。

use crate::{Polynomial, Workspace, arithmetic::{product_len, require_monic}, dense::{input, observe, one, short, zero}, workspace::table};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    FieldArithmetic, IntegerSign, NaturalRef, RationalRef, RationalSlot, div_rem_natural, field_integer,
    natural_div_rem_capacity, natural_sub_capacity, sub_natural,
};

pub(crate) fn validate_modulus(modulus: &NaturalRef<'_>, cancel: CancellationToken<'_>) -> Result<()> {
    observe(cancel)?;
    if modulus.limbs().is_empty() || modulus.limbs() == [1] {
        return Err(input());
    }
    Ok(())
}

// 余数在 [0,M)，对负非零余量用 M−r。先核 Z，不能静默截断有理系数。
pub(crate) fn residue<'r>(
    value: &RationalRef<'_, '_>, modulus: &NaturalRef<'_>,
    quotient: &mut RationalSlot<'_>, remainder: &'r mut RationalSlot<'_>,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'r, 'static>> {
    if value.denominator().limbs() != [1] {
        return Err(input());
    }
    let n = value.numerator().magnitude();
    let (qc, rc) = natural_div_rem_capacity(n, modulus)?;
    let (_, r) = div_rem_natural(
        n, modulus, quotient.numerator, remainder.numerator, &qc, &rc, cancel,
    )?;
    if r.limbs().is_empty() {
        return field_integer(IntegerSign::Zero, &[], cancel);
    }
    if matches!(value.numerator().sign(), IntegerSign::Negative) {
        let cap = natural_sub_capacity(modulus)?;
        let positive = sub_natural(modulus, &r, remainder.denominator, &cap, cancel)?;
        let n = positive.limbs().len();
        return field_integer(IntegerSign::Positive, &remainder.denominator[..n], cancel);
    }
    let n = r.limbs().len();
    field_integer(IntegerSign::Positive, &remainder.numerator[..n], cancel)
}

/// (Z/MZ)[X] 的首一商余，任意 M≥2。输入整数系数允许负值。
/// 每次更新立即约简系数，无逆元前件；返回商余均为规范剩余。
pub fn modular_div_rem_monic<'a>(
    dividend: &Polynomial<'_>, divisor: &Polynomial<'_>, modulus: &NaturalRef<'_>,
    mut output: &'a mut [u32], ws: &mut Workspace<'_, '_>,
) -> Result<(Polynomial<'a>, Polynomial<'a>)> {
    let cancel = ws.cancel;
    validate_modulus(modulus, cancel)?;
    divisor.require_integer(cancel)?;
    let n = dividend.len(cancel)?;
    let m = require_monic(divisor, cancel)?;
    let mut q = table(&mut output, if n >= m { n - m + 1 } else { 0 }, ws)?;
    let mut r = table(&mut output, n, ws)?;
    residues(dividend, modulus, &mut r, ws)?;
    reduce_monic(&mut r, divisor, modulus, Some(&mut q), ws)?;
    Ok((q, r))
}

pub(crate) fn residues(source: &Polynomial<'_>, modulus: &NaturalRef<'_>, output: &mut Polynomial<'_>, ws: &mut Workspace<'_, '_>) -> Result<()> {
    let cancel = ws.cancel;
    output.clear(cancel)?;
    let [q, r, ..] = &mut ws.storage.slots;
    for i in 0..source.len(cancel)? {
        let c = source.coefficient(i, cancel)?;
        output.set(i, &residue(&c, modulus, q, r, cancel)?, cancel)?;
    }
    Ok(())
}

pub(crate) fn reduce_monic(
    work: &mut Polynomial<'_>, divisor: &Polynomial<'_>, modulus: &NaturalRef<'_>,
    mut quotient: Option<&mut Polynomial<'_>>, ws: &mut Workspace<'_, '_>,
) -> Result<()> {
    let cancel = ws.cancel;
    let m = divisor.len(cancel)?;
    if let Some(q) = &mut quotient {
        q.clear(cancel)?;
    }
    let [lead, product, diff, q, r, divisor_residue] = &mut ws.storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
    while work.len(cancel)? >= m {
        let i = work.len(cancel)? - m;
        let a = work.coefficient(i + m - 1, cancel)?.copy_to(lead.reborrow(), cancel)?;
        if let Some(out) = &mut quotient {
            out.set(i, &a, cancel)?;
        }
        for j in 0..m - 1 {
            let raw = divisor.coefficient(j, cancel)?;
            let b = residue(&raw, modulus, q, divisor_residue, cancel)?;
            let prod = ops.mul(&a, &b, product.reborrow())?;
            let next = ops.sub(&work.coefficient(i + j, cancel)?, &prod, diff.reborrow())?;
            work.set(i + j, &residue(&next, modulus, q, r, cancel)?, cancel)?;
        }
        work.set(i + m - 1, &field_integer(IntegerSign::Zero, &[], cancel)?, cancel)?;
    }
    Ok(())
}

pub(crate) fn product_mod(
    left: &Polynomial<'_>, right: &Polynomial<'_>, modulus: &NaturalRef<'_>,
    output: &mut Polynomial<'_>, ws: &mut Workspace<'_, '_>,
) -> Result<()> {
    let cancel = ws.cancel;
    output.clear(cancel)?;
    let n = left.len(cancel)?;
    let m = right.len(cancel)?;
    if product_len(n, m)? > output.capacity() {
        return Err(short());
    }
    let [left_residue, right_residue, product, sum, q, r] = &mut ws.storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
    for i in 0..n {
        let x = residue(&left.coefficient(i, cancel)?, modulus, q, left_residue, cancel)?;
        if zero(&x) {
            continue;
        }
        for j in 0..m {
            let y = residue(&right.coefficient(j, cancel)?, modulus, q, right_residue, cancel)?;
            if zero(&y) {
                continue;
            }
            let term = ops.mul(&x, &y, product.reborrow())?;
            let old = output.coefficient(i + j, cancel)?;
            let next = ops.add(&old, &term, sum.reborrow())?;
            output.set(i + j, &residue(&next, modulus, q, r, cancel)?, cancel)?;
        }
    }
    Ok(())
}

/// 合数模环中求 A·B mod (f,M)，f 必须是正次数的首一整数多项式。
/// 输出区保留 n_A+n_B−1 槽，乘加和消元中间量逐步约简，时间 O(n_A n_B + (n_A+n_B)deg(f))。
pub fn modular_multiply<'a>(
    left: &Polynomial<'_>, right: &Polynomial<'_>, divisor: &Polynomial<'_>, modulus: &NaturalRef<'_>,
    mut output: &'a mut [u32], ws: &mut Workspace<'_, '_>,
) -> Result<Polynomial<'a>> {
    let cancel = ws.cancel;
    validate_modulus(modulus, cancel)?;
    divisor.require_integer(cancel)?;
    if require_monic(divisor, cancel)? < 2 {
        return Err(input());
    }
    left.require_integer(cancel)?;
    right.require_integer(cancel)?;
    let mut work = table(&mut output, product_len(left.len(cancel)?, right.len(cancel)?)?, ws)?;
    product_mod(left, right, modulus, &mut work, ws)?;
    reduce_monic(&mut work, divisor, modulus, None, ws)?;
    Ok(work)
}

/// 从最高非零位向低位读取自然数指数，求 A^e mod (f,M)。允许合数 M≥2。
/// e=0 给出 1，f 须正次数首一。需要 max(n_A,deg(f))+deg(f)+2deg(f)−1 个独占系数槽。
/// 基底先约简，每位最多两次模乘，使用 O(deg(f)²·bit(e)) 次系数原语。
pub fn modular_power<'a>(
    base: &Polynomial<'_>, exponent: &NaturalRef<'_>, divisor: &Polynomial<'_>, modulus: &NaturalRef<'_>,
    mut storage: &'a mut [u32], ws: &mut Workspace<'_, '_>,
) -> Result<Polynomial<'a>> {
    let cancel = ws.cancel;
    validate_modulus(modulus, cancel)?;
    divisor.require_integer(cancel)?;
    let degree = require_monic(divisor, cancel)? - 1;
    if degree == 0 {
        return Err(input());
    }
    let mut reduced = table(&mut storage, base.len(cancel)?.max(degree), ws)?;
    let mut result = table(&mut storage, degree, ws)?;
    let mut work = table(&mut storage, product_len(degree, degree)?, ws)?;
    residues(base, modulus, &mut reduced, ws)?;
    reduce_monic(&mut reduced, divisor, modulus, None, ws)?;
    result.set(0, &one(cancel)?, cancel)?;
    let mut leading = true;
    for &word in exponent.limbs().iter().rev() {
        let start = if leading { 32 - word.leading_zeros() } else { 32 };
        leading = false;
        for i in (0..start).rev() {
            observe(cancel)?;
            power_step(&result, &result, divisor, modulus, &mut work, ws)?;
            result.copy_from(&work, cancel)?;
            if (word >> i) & 1 != 0 {
                power_step(&result, &reduced, divisor, modulus, &mut work, ws)?;
                result.copy_from(&work, cancel)?;
            }
        }
    }
    Ok(result)
}

fn power_step(
    a: &Polynomial<'_>, b: &Polynomial<'_>, divisor: &Polynomial<'_>, modulus: &NaturalRef<'_>,
    work: &mut Polynomial<'_>, ws: &mut Workspace<'_, '_>,
) -> Result<()> {
    product_mod(a, b, modulus, work, ws)?;
    reduce_monic(work, divisor, modulus, None, ws)
}
