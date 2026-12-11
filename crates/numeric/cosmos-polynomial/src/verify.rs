//! 对源多项式及低次覆盖身份的独立核对。

use crate::{
    Coverage, Polynomial, Roots, Workspace,
    arithmetic::{derivative_into, divide, equal},
    coverage::{Tables, packed_factor},
    dense::{one, zero},
    modulus::check_modulus,
    modular::{product_mod, residues},
    normalize::normalize,
    prime::{self, Prime},
    recombine::collect,
    seed::Seed,
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{IntegerSign, RationalRef, compare_natural, same_rational};
use core::cmp::Ordering;

/// 独立核对绑定至 source 的首一尺度、平方自由身份、全部低次约化和提升乘积。
/// 成功使用经过核对的模块重建实根。无需重新搜索素数、Euclid 生成 G 或重新 Hensel。
/// 非法记录、取消或容量不足均不能交付空根结论。几何来源及坐标配对由调用者另行核对。
/// 空间沿 low_degree_words 与 Workspace，时间受整数商余、模乘和有限域覆盖循环控制。
pub fn check_low_degree_coverage<'a>(
    source: &Polynomial<'_>, proof: Coverage<'_, '_>, prime_limit: u32,
    storage: &'a mut [u32], ws: &mut Workspace<'_, '_>,
) -> Result<Roots<'a>> {
    let cancel = ws.cancel;
    let n = source.len(cancel)?;
    let Tables {
        proof: mut calculated, mut roots, mut p, mut a, mut b, mut c, mut tiny, narrow_a, narrow_b,
    } = Tables::new(storage, n, ws)?;
    normalize(source, &mut p, &mut calculated.meta, &mut a, &mut tiny[0], ws)?;
    ensure(same_rational(&calculated.meta.coefficient(0, cancel)?, &proof.meta.coefficient(0, cancel)?, cancel)?)?;
    identities(&p, &proof, [&mut a, &mut b, &mut c], ws)?;
    if let Some(prime) = proof.prime {
        ensure(proof.q.len(cancel)? > 3 && prime <= prime_limit && prime::is_prime(prime, cancel)?)?;
        let prime = Prime(prime);
        ensure(prime::good(proof.q, proof.k, prime, narrow_a, narrow_b, cancel)?)?;
        ensure(proof.meta.len(cancel)? == 2)?;
        let m = proof.meta.coefficient(1, cancel)?;
        ensure(check_modulus(proof.q, prime, &m, ws)?)?;
        modular_witness(&proof, &m, prime, [&mut a, &mut b, &mut tiny[0]], narrow_a, ws)?;
    } else {
        ensure(proof.meta.len(cancel)? == 1 && proof.linear == 0 && proof.quadratic == 0)?;
        ensure(proof.lifted.is_zero(cancel)? && proof.tail.is_zero(cancel)? && proof.q.len(cancel)? <= 3)?;
        // Q 和 K 只余小次数，直接长除证明有理互素。
        a.copy_from(proof.q, cancel)?;
        b.copy_from(proof.k, cancel)?;
        while !b.is_zero(cancel)? {
            divide(&mut a, &b, None, false, ws)?;
            core::mem::swap(&mut a, &mut b);
        }
        ensure(a.len(cancel)? == 1)?;
    }
    let [f, g, product, centered, ..] = &mut tiny;
    collect(proof, &mut roots, [f, g, product, centered, &mut a], ws)?;
    Ok(roots)
}

fn identities(
    p: &Polynomial<'_>, proof: &Coverage<'_, '_>,
    [a, b, derivative]: [&mut Polynomial<'_>; 3], ws: &mut Workspace<'_, '_>,
) -> Result<()> {
    let cancel = ws.cancel;
    let n = p.len(cancel)?;
    ensure(proof.g.len(cancel)? <= n && proof.q.len(cancel)? <= n && proof.k.len(cancel)? < n)?;
    monic_integer(proof.g, cancel)?;
    monic_integer(proof.q, cancel)?;
    proof.k.require_integer(cancel)?;
    a.copy_from(p, cancel)?;
    divide(a, proof.g, Some(b), true, ws)?;
    ensure(a.is_zero(cancel)? && equal(b, proof.q, cancel)?)?;
    derivative_into(p, derivative, ws)?;
    a.copy_from(derivative, cancel)?;
    divide(a, proof.g, Some(b), true, ws)?;
    ensure(a.is_zero(cancel)? && equal(b, proof.k, cancel)?)
}

fn modular_witness(
    proof: &Coverage<'_, '_>, modulus: &RationalRef<'_, '_>, prime: Prime,
    [a, b, f]: [&mut Polynomial<'_>; 3], narrow: &mut [u32], ws: &mut Workspace<'_, '_>,
) -> Result<()> {
    let cancel = ws.cancel;
    let degree = proof.q.len(cancel)? - 1;
    let low = proof.linear.checked_add(
        proof.quadratic.checked_mul(2).ok_or_else(rejected)?
    ).ok_or_else(rejected)?;
    ensure(low <= degree)?;
    let count = proof.linear + proof.quadratic;
    ensure(proof.lifted.len(cancel)? <= 2 * count)?;
    let tail_len = proof.tail.len(cancel)?;
    ensure(tail_len == degree - low + 1)?;
    monic_integer(proof.tail, cancel)?;

    for i in 0..tail_len {
        canonical_residue(&proof.tail.coefficient(i, cancel)?, modulus, cancel)?;
    }
    let n = prime.write(proof.tail, narrow, cancel)?;
    no_low_degree(&narrow[..n], prime, cancel)?;
    a.copy_from(proof.tail, cancel)?;
    let mut previous = None;
    for i in 0..count {
        let c = proof.lifted.coefficient(2 * i, cancel)?;
        let b = proof.lifted.coefficient(2 * i + 1, cancel)?;
        canonical_residue(&c, modulus, cancel)?;
        canonical_residue(&b, modulus, cancel)?;
        let degree = if i < proof.linear { 1 } else { 2 };
        ensure(degree == 2 || zero(&b))?;
        let seed = Seed { c: prime.coeff(&c, cancel)?, b: prime.coeff(&b, cancel)?, degree };
        ensure(seed.irreducible(prime))?;
        let key = (seed.degree, seed.b, seed.c);
        ensure(previous.is_none_or(|p| p < key))?;
        previous = Some(key);
    }
    // 独立按整体余因子向上乘回，生产侧走逐次商余向下提取。
    let (mut current, mut next) = (a, b);
    for i in 0..count {
        packed_factor(proof.lifted, i, proof.linear, f, cancel)?;
        product_mod(current, f, modulus.numerator().magnitude(), next, ws)?;
        core::mem::swap(&mut current, &mut next);
    }
    residues(proof.q, modulus.numerator().magnitude(), next, ws)?;
    ensure(equal(current, next, cancel)?)
}

fn no_low_degree(tail: &[u32], prime: Prime, cancel: CancellationToken<'_>) -> Result<()> {
    if tail.len() <= 1 {
        return Ok(());
    }
    // 在小素数域穷尽检查。长高次尾因子无需完全分解。
    for c in 0..prime.0 {
        let seed = Seed { c, b: 0, degree: 1 };
        ensure(seed.eval(tail, prime, cancel)? != [0, 0])?;
    }
    if tail.len() >= 3 {
        for b in 0..prime.0 {
            for c in 0..prime.0 {
                crate::dense::observe(cancel)?;
                let seed = Seed { c, b, degree: 2 };
                if seed.irreducible(prime) {
                    ensure(seed.eval(tail, prime, cancel)? != [0, 0])?;
                }
            }
        }
    }
    Ok(())
}

fn canonical_residue(
    c: &RationalRef<'_, '_>, modulus: &RationalRef<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<()> {
    ensure(c.denominator().limbs() == [1] && !matches!(c.numerator().sign(), IntegerSign::Negative))?;
    ensure(compare_natural(c.numerator().magnitude(), modulus.numerator().magnitude(), cancel)? == Ordering::Less)
}

fn monic_integer(p: &Polynomial<'_>, cancel: CancellationToken<'_>) -> Result<()> {
    let len = p.len(cancel)?;
    ensure(len != 0 && same_rational(&p.coefficient(len - 1, cancel)?, &one(cancel)?, cancel)?)?;
    p.require_integer(cancel)
}

fn rejected() -> Error { Error::new(ErrorCode::CandidateRejected) }

fn ensure(test: bool) -> Result<()> {
    if test { Ok(()) } else { Err(rejected()) }
}
