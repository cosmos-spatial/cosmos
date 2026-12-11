//! 特征零平方自由分解和商余身份。

use crate::{Polynomial, Workspace, arithmetic::{derivative_into, divide}, dense::{one, zero}};
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_numeric::FieldArithmetic;

pub(crate) fn invariant() -> Error {
    Error::new(ErrorCode::InternalInvariantViolation)
}

/// 用 Q 上 Euclid 求首一 G=gcd(P,P')，然后在 Z 上分别整除得到 Q 和 K。
/// 整数首一 P 保证 G、Q 为整数。K 未必首一。工作表交替，仅保留两个 Euclid 状态。
/// O(n²) 次系数原语，可能有高度增长；所有中间量受显式位宽限制。
pub(crate) fn square_free(
    p: &Polynomial<'_>, g: &mut Polynomial<'_>, q: &mut Polynomial<'_>, k: &mut Polynomial<'_>,
    [x, y, derivative]: [&mut Polynomial<'_>; 3], ws: &mut Workspace<'_, '_>,
) -> Result<()> {
    let cancel = ws.cancel;
    derivative_into(p, derivative, ws)?;
    x.copy_from(p, cancel)?;
    y.copy_from(derivative, cancel)?;
    while !y.is_zero(cancel)? {
        divide(x, y, None, false, ws)?;
        core::mem::swap(x, y);
    }
    monic_into(x, g, ws)?;
    g.require_integer(cancel)?;
    x.copy_from(p, cancel)?;
    divide(x, g, Some(q), true, ws)?;
    if !x.is_zero(cancel)? {
        return Err(invariant());
    }
    x.copy_from(derivative, cancel)?;
    divide(x, g, Some(k), true, ws)?;
    if !x.is_zero(cancel)? {
        return Err(invariant());
    }
    Ok(())
}

fn monic_into(source: &Polynomial<'_>, output: &mut Polynomial<'_>, ws: &mut Workspace<'_, '_>) -> Result<()> {
    let cancel = ws.cancel;
    let n = source.len(cancel)?;
    if n == 0 {
        return Err(invariant());
    }
    let leading = source.coefficient(n - 1, cancel)?;
    let [tmp, ..] = &mut ws.storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
    output.clear(cancel)?;
    output.set(n - 1, &one(cancel)?, cancel)?;
    for i in 0..n - 1 {
        let c = source.coefficient(i, cancel)?;
        if !zero(&c) {
            output.set(i, &ops.div(&c, &leading, tmp.reborrow())?, cancel)?;
        }
    }
    Ok(())
}
