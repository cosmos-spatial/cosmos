//! 有理输入清分母及首一整多项式根的精确尺度。

use crate::{Polynomial, Workspace, dense::{input, one, zero}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    FieldArithmetic, IntegerSign, RationalRef, RationalSlot, RationalWorkspace, field_integer,
    gcd_natural, natural_gcd_capacity,
};

/// 把非零有理多项式变为首一整数 P，输出 λ>0 满足 root(P)=λ·root(H)。
/// 有效长度含常数。非零常数化为 1，零输入没有有限低次根集。
/// 先取正分母最小公倍数，再除内容、统一首项符号。精确乘幂沿系数下降次序递推。
/// O(n) 次整数 GCD 或有理运算。系数高度由实际槽宽限制，超限或取消不交付部分结果。
pub(crate) fn normalize(
    source: &Polynomial<'_>, p: &mut Polynomial<'_>, scale: &mut Polynomial<'_>,
    unscaled: &mut Polynomial<'_>, work: &mut Polynomial<'_>, ws: &mut Workspace<'_, '_>,
) -> Result<()> {
    let cancel = ws.cancel;
    let n = source.len(cancel)?;
    if n == 0 {
        return Err(input());
    }
    let unit = one(cancel)?;
    p.clear(cancel)?;
    scale.clear(cancel)?;
    p.set(n - 1, &unit, cancel)?;
    scale.set(0, &unit, cancel)?;
    if n == 1 {
        return Ok(());
    }
    primitive_input(source, unscaled, work, ws)?;
    let sign = unscaled.coefficient(n - 1, cancel)?.numerator().sign();
    let [div, prod, next, ..] = &mut ws.storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
    let content = work.coefficient(1, cancel)?;
    let c = if matches!(sign, IntegerSign::Negative) {
        content.into_negated()
    } else {
        content
    };
    let lambda = ops.div(&unscaled.coefficient(n - 1, cancel)?, &c, div.reborrow())?;
    scale.set(0, &lambda, cancel)?;
    work.set(2, &unit, cancel)?;
    for i in (0..n - 1).rev() {
        let content = work.coefficient(1, cancel)?;
        let c = if matches!(sign, IntegerSign::Negative) { content.into_negated() } else { content };
        let coeff = ops.div(&unscaled.coefficient(i, cancel)?, &c, div.reborrow())?;
        let power = work.coefficient(2, cancel)?;
        p.set(i, &ops.mul(&coeff, &power, prod.reborrow())?, cancel)?;
        if i != 0 {
            let next = ops.mul(&power, &scale.coefficient(0, cancel)?, next.reborrow())?;
            work.set(2, &next, cancel)?;
        }
    }
    Ok(())
}

fn primitive_input(
    source: &Polynomial<'_>, output: &mut Polynomial<'_>, state: &mut Polynomial<'_>, ws: &mut Workspace<'_, '_>,
) -> Result<()> {
    let cancel = ws.cancel;
    let n = source.len(cancel)?;
    state.clear(cancel)?;
    output.clear(cancel)?;
    state.set(0, &one(cancel)?, cancel)?;
    let [g, div, product, ..] = &mut ws.storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
    for i in 0..n {
        let c = source.coefficient(i, cancel)?;
        let denom = field_integer(IntegerSign::Positive, c.denominator().limbs(), cancel)?;
        if denom.numerator().magnitude().limbs() == [1] {
            continue;
        }
        let common = state.coefficient(0, cancel)?;
        let gcd = integer_gcd(&common, &denom, g.reborrow(), ops.workspace, cancel)?;
        let partial = ops.div(&common, &gcd, div.reborrow())?;
        let lcm = ops.mul(&partial, &denom, product.reborrow())?;
        state.set(0, &lcm, cancel)?;
    }
    for i in 0..n {
        let value = source.coefficient(i, cancel)?;
        if zero(&value) {
            continue;
        }
        let common = state.coefficient(0, cancel)?;
        let scaled = ops.mul(&value, &common, product.reborrow())?;
        output.set(i, &scaled, cancel)?;
        let content = state.coefficient(1, cancel)?;
        if content.numerator().magnitude().limbs() != [1] {
            let gcd = integer_gcd(&content, &scaled, g.reborrow(), ops.workspace, cancel)?;
            state.set(1, &gcd, cancel)?;
        }
    }
    Ok(())
}

fn integer_gcd<'a>(
    left: &RationalRef<'_, '_>, right: &RationalRef<'_, '_>, output: RationalSlot<'a>,
    work: &mut RationalWorkspace<'_>, cancel: CancellationToken<'_>,
) -> Result<RationalRef<'a, 'static>> {
    let x = left.numerator().magnitude();
    let y = right.numerator().magnitude();
    let (cap, scratch) = natural_gcd_capacity(x, y)?;
    let RationalWorkspace { r0, r1, r2, .. } = work.reborrow();
    let g = gcd_natural(x, y, output.numerator, r0, r1, r2, &cap, &scratch, cancel)?;
    let n = g.limbs().len();
    field_integer(
        if n == 0 { IntegerSign::Zero } else { IntegerSign::Positive },
        &output.numerator[..n],
        cancel,
    )
}
