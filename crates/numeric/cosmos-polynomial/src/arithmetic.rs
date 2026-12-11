//! 稠密精确卷积、加减和多项式消元。

use crate::{Polynomial, Workspace, dense::{input, one, positive_word, short, zero}, workspace::table};
use cosmos_foundation::Result;
use cosmos_numeric::{FieldArithmetic, same_rational};

/// Q[X] 系数逐项求和。时间为 O(max(n,m)) 次有理原语，结果只借输出字区。
pub fn add<'a>(left: &Polynomial<'_>, right: &Polynomial<'_>, mut output: &'a mut [u32], ws: &mut Workspace<'_, '_>) -> Result<Polynomial<'a>> {
    let n = left.len(ws.cancel)?.max(right.len(ws.cancel)?);
    let mut result = table(&mut output, n, ws)?;
    sum_into(left, right, false, &mut result, ws)?;
    Ok(result)
}

/// Q[X] 系数逐项求差。容量及取消原传，失败不交付多项式。
pub fn subtract<'a>(left: &Polynomial<'_>, right: &Polynomial<'_>, mut output: &'a mut [u32], ws: &mut Workspace<'_, '_>) -> Result<Polynomial<'a>> {
    let n = left.len(ws.cancel)?.max(right.len(ws.cancel)?);
    let mut result = table(&mut output, n, ws)?;
    sum_into(left, right, true, &mut result, ws)?;
    Ok(result)
}

fn sum_into(
    left: &Polynomial<'_>, right: &Polynomial<'_>, subtract: bool, result: &mut Polynomial<'_>, ws: &mut Workspace<'_, '_>,
) -> Result<()> {
    let cancel = ws.cancel;
    let [tmp, ..] = &mut ws.storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
    for i in 0..result.capacity() {
        let x = left.coefficient(i, cancel)?;
        let y = right.coefficient(i, cancel)?;
        let value = if subtract { ops.sub(&x, &y, tmp.reborrow())? } else { ops.add(&x, &y, tmp.reborrow())? };
        result.set(i, &value, cancel)?;
    }
    Ok(())
}

pub(crate) fn product_len(n: usize, m: usize) -> Result<usize> {
    if n == 0 || m == 0 {
        return Ok(0);
    }
    n.checked_add(m - 1).ok_or_else(short)
}

/// Q[X] 精确卷积，整数输入自然保持在 Z[X]。O(nm) 次有理乘加。
/// 每次卷积更新独占持久结果和两个临时系数，未完成结果不交付。
pub fn multiply<'a>(left: &Polynomial<'_>, right: &Polynomial<'_>, mut output: &'a mut [u32], ws: &mut Workspace<'_, '_>) -> Result<Polynomial<'a>> {
    let cancel = ws.cancel;
    let n = left.len(cancel)?;
    let m = right.len(cancel)?;
    let mut result = table(&mut output, product_len(n, m)?, ws)?;
    if result.capacity() == 0 {
        return Ok(result);
    }
    let [tmp, sum, ..] = &mut ws.storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
    for i in 0..n {
        let x = left.coefficient(i, cancel)?;
        if zero(&x) {
            continue;
        }
        for j in 0..m {
            let y = right.coefficient(j, cancel)?;
            if zero(&y) {
                continue;
            }
            let product = ops.mul(&x, &y, tmp.reborrow())?;
            let value = ops.add(&result.coefficient(i + j, cancel)?, &product, sum.reborrow())?;
            result.set(i + j, &value, cancel)?;
        }
    }
    Ok(result)
}

/// 形式导数。O(n) 次有理乘，次数索引用完整 usize 的低字在前表示。
pub fn derivative<'a>(source: &Polynomial<'_>, mut output: &'a mut [u32], ws: &mut Workspace<'_, '_>) -> Result<Polynomial<'a>> {
    let mut result = table(&mut output, source.len(ws.cancel)?.saturating_sub(1), ws)?;
    derivative_into(source, &mut result, ws)?;
    Ok(result)
}

pub(crate) fn derivative_into(source: &Polynomial<'_>, out: &mut Polynomial<'_>, ws: &mut Workspace<'_, '_>) -> Result<()> {
    let cancel = ws.cancel;
    let [tmp, ..] = &mut ws.storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
    out.clear(cancel)?;
    for i in 1..source.len(cancel)? {
        let i = u64::try_from(i).map_err(|_| short())?;
        let index = [i as u32, (i >> 32) as u32];
        let scale = if index[1] == 0 {
            positive_word(index.first_chunk().ok_or_else(short)?, cancel)?
        } else {
            cosmos_numeric::field_integer(cosmos_numeric::IntegerSign::Positive, &index, cancel)?
        };
        let term = ops.mul(&source.coefficient(i as usize, cancel)?, &scale, tmp.reborrow())?;
        out.set(i as usize - 1, &term, cancel)?;
    }
    Ok(())
}

/// Z[X] 的首一商余。处理零被除数、低次数及常数除式 1。
/// 维护 dividend = divisor·quotient + work；每轮消去最高项，O((n−m+1)m) 系数乘减。
/// 配合保守位宽或逐项容量失败使用，不回退到近似算术。
pub fn div_rem_monic<'a>(
    dividend: &Polynomial<'_>, divisor: &Polynomial<'_>, mut output: &'a mut [u32], ws: &mut Workspace<'_, '_>,
) -> Result<(Polynomial<'a>, Polynomial<'a>)> {
    let cancel = ws.cancel;
    dividend.require_integer(cancel)?;
    divisor.require_integer(cancel)?;
    let n = dividend.len(cancel)?;
    let m = require_monic(divisor, cancel)?;
    let mut q = table(&mut output, if n >= m { n - m + 1 } else { 0 }, ws)?;
    let mut r = table(&mut output, n, ws)?;
    r.copy_from(dividend, cancel)?;
    divide(&mut r, divisor, Some(&mut q), true, ws)?;
    Ok((q, r))
}

pub(crate) fn require_monic(divisor: &Polynomial<'_>, cancel: cosmos_foundation::CancellationToken<'_>) -> Result<usize> {
    let n = divisor.len(cancel)?;
    if n == 0 || !same_rational(&divisor.coefficient(n - 1, cancel)?, &one(cancel)?, cancel)? {
        return Err(input());
    }
    Ok(n)
}

pub(crate) fn divide(
    remainder: &mut Polynomial<'_>, divisor: &Polynomial<'_>, mut quotient: Option<&mut Polynomial<'_>>,
    monic: bool, ws: &mut Workspace<'_, '_>,
) -> Result<()> {
    let cancel = ws.cancel;
    let m = divisor.len(cancel)?;
    if m == 0 {
        return Err(input());
    }
    if let Some(q) = &mut quotient {
        q.clear(cancel)?;
    }
    let leading = divisor.coefficient(m - 1, cancel)?;
    let [saved, factor, product, difference, ..] = &mut ws.storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut ws.storage.arithmetic, cancel };
    while remainder.len(cancel)? >= m {
        let shift = remainder.len(cancel)? - m;
        let top = remainder.coefficient(shift + m - 1, cancel)?;
        let coefficient = if monic {
            top.copy_to(saved.reborrow(), cancel)?
        } else {
            ops.div(&top, &leading, factor.reborrow())?
        };
        if let Some(q) = &mut quotient {
            q.set(shift, &coefficient, cancel)?;
        }
        // 最高项由精确选择的消元系数抵消，末位显式置零。
        for j in 0..m - 1 {
            let term = ops.mul(&coefficient, &divisor.coefficient(j, cancel)?, product.reborrow())?;
            let new = ops.sub(&remainder.coefficient(shift + j, cancel)?, &term, difference.reborrow())?;
            remainder.set(shift + j, &new, cancel)?;
        }
        remainder.set(
            shift + m - 1,
            &cosmos_numeric::field_integer(cosmos_numeric::IntegerSign::Zero, &[], cancel)?,
            cancel,
        )?;
    }
    Ok(())
}

pub(crate) fn equal(left: &Polynomial<'_>, right: &Polynomial<'_>, cancel: cosmos_foundation::CancellationToken<'_>) -> Result<bool> {
    let n = left.len(cancel)?;
    if right.len(cancel)? != n {
        return Ok(false);
    }
    for i in 0..n {
        if !same_rational(&left.coefficient(i, cancel)?, &right.coefficient(i, cancel)?, cancel)? {
            return Ok(false);
        }
    }
    Ok(true)
}
