//! AL 的三类低次重组及真实首一整除。

use crate::{
    Coverage, Polynomial, Roots, Workspace, arithmetic::divide, coverage::packed_factor,
    dense::{one, zero}, modular::product_mod, square_free::invariant,
};
use cosmos_foundation::Result;

/// 由已完整约化和提升的记录得到全部实分支。每种模模式只出现一次。
/// 大于居中界的假候选也必须通过真实首一整除，真实整因子自动满足系数界。
/// O(n²) 次候选，单个低次除式至多 O(n) 次系数乘减，算术位宽另计。
pub(crate) fn collect(
    proof: Coverage<'_, '_>, roots: &mut Roots<'_>,
    [first, second, product, centered, remainder]: [&mut Polynomial<'_>; 5],
    ws: &mut Workspace<'_, '_>,
) -> Result<()> {
    let cancel = ws.cancel;
    let scale = proof.meta.coefficient(0, cancel)?;
    if proof.prime.is_none() {
        return roots.append(proof.q, &scale, false, ws);
    }
    let modulus = proof.meta.coefficient(1, cancel)?;
    let count = proof.linear.checked_add(proof.quadratic).ok_or_else(invariant)?;
    for i in 0..count {
        packed_factor(proof.lifted, i, proof.linear, first, cancel)?;
        emit(first, proof.q, &modulus, &scale, roots, centered, remainder, ws)?;
        if i < proof.linear {
            for j in i + 1..proof.linear {
                packed_factor(proof.lifted, j, proof.linear, second, cancel)?;
                product_mod(first, second, modulus.numerator().magnitude(), product, ws)?;
                emit(product, proof.q, &modulus, &scale, roots, centered, remainder, ws)?;
            }
        }
    }
    Ok(())
}

fn emit(
    residues: &Polynomial<'_>, q: &Polynomial<'_>,
    modulus: &cosmos_numeric::RationalRef<'_, '_>, scale: &cosmos_numeric::RationalRef<'_, '_>,
    roots: &mut Roots<'_>, centered: &mut Polynomial<'_>, remainder: &mut Polynomial<'_>,
    ws: &mut Workspace<'_, '_>,
) -> Result<()> {
    let cancel = ws.cancel;
    let degree = residues.len(cancel)? - 1;
    centered.clear(cancel)?;
    centered.set(degree, &one(cancel)?, cancel)?;
    for i in 0..degree {
        crate::lift::center_into(&residues.coefficient(i, cancel)?, modulus, centered, i, ws)?;
    }
    let divides = if degree == 1 && zero(&centered.coefficient(0, cancel)?) {
        // X 的首一余式就是常数项，零轴无需复制或消元。
        zero(&q.coefficient(0, cancel)?)
    } else {
        remainder.copy_from(q, cancel)?;
        divide(remainder, centered, None, true, ws)?;
        remainder.is_zero(cancel)?
    };
    if divides {
        roots.append(centered, scale, true, ws)?;
    }
    Ok(())
}
