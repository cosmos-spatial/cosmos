//! Q(√d) 内的精确主平方根准入及直接校验。

use crate::{
    FieldArithmetic, FieldStorage, IntegerSign, QuadraticRoot, RationalRef, RationalSlot,
    common::observe, field_arithmetic::sign, field_integer, same_rational,
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use core::cmp::Ordering;

/// 给定正非平方有理 d，精确求 u+v√d 在指定二次域的非负主根。
/// 非法 d 返回 ContractMismatch。负实值、非负域外值、容量和取消各有独立结果。
/// 成功 r、s 为规范有理，数学分类不占用输出。Err 不交付部分根，使用中的暂存可脏。
/// 调用方提供十个有理暂存槽、八个自然数槽及两个独占输出槽，均已初始化。
/// L 为最大输入位长。常数次按实际位宽受检的有理四则及平方检验，保守时间 O(L³)、
/// 辅助 O(L) 位。无分配或共享写，不缓存域分类。
pub fn quadratic_main_sqrt<'o>(
    d: &RationalRef<'_, '_>,
    u: &RationalRef<'_, '_>,
    v: &RationalRef<'_, '_>,
    output: [RationalSlot<'o>; 2],
    storage: &mut FieldStorage<'_, 10>,
    cancel: CancellationToken<'_>,
) -> Result<QuadraticRoot<'o>> {
    observe(cancel)?;
    if sign(d) != Ordering::Greater {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    let [
        p,
        q,
        v2,
        norm,
        norm_root,
        numerator,
        half,
        r_first,
        r_second,
        s_slot,
    ] = &mut storage.slots;
    let mut ops = FieldArithmetic {
        workspace: &mut storage.arithmetic,
        cancel,
    };
    if ops.sqrt(d, p.reborrow())?.is_some() {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    let zero = field_integer(IntegerSign::Zero, &[], cancel)?;
    if sign(v) == Ordering::Equal {
        if sign(u) == Ordering::Less {
            return Ok(QuadraticRoot::NoRealRoot);
        }
        if let Some(root) = ops.sqrt(u, p.reborrow())? {
            return write(&root, &zero, output, cancel);
        }
        let divided = ops.div(u, d, q.reborrow())?;
        return match ops.sqrt(&divided, p.reborrow())? {
            Some(root) => write(&zero, &root, output, cancel),
            None => Ok(QuadraticRoot::OutsideField),
        };
    }
    let us = sign(u);
    let vs = sign(v);
    if vs == Ordering::Less && us != Ordering::Greater {
        return Ok(QuadraticRoot::NoRealRoot);
    }
    let uu = ops.mul(u, u, p.reborrow())?;
    let vv = ops.mul(v, v, v2.reborrow())?;
    let dvv = ops.mul(d, &vv, q.reborrow())?;
    let n = ops.sub(&uu, &dvv, norm.reborrow())?;
    let ns = sign(&n);
    // 异号时 z 的符号来自 N=(u+v√d)(u−v√d)，第二因子与 u 同号。
    if us != Ordering::Equal && us != vs && ns != Ordering::Equal && us != ns {
        return Ok(QuadraticRoot::NoRealRoot);
    }
    if ns == Ordering::Less {
        return Ok(QuadraticRoot::OutsideField);
    }
    let Some(w) = ops.sqrt(&n, norm_root.reborrow())? else {
        return Ok(QuadraticRoot::OutsideField);
    };

    // (r²−ds²)²=N。对两个候选单独检查严格正的 r² 及有理平方资格。
    let two = field_integer(IntegerSign::Positive, &[2], cancel)?;
    let r = match candidate(u, &w, &two, numerator, half, r_first.reborrow(), &mut ops)? {
        Some(value) => value,
        None => {
            if sign(&w) == Ordering::Equal {
                return Ok(QuadraticRoot::OutsideField);
            }
            let negative = w.negated(cancel)?;
            let Some(value) = candidate(
                u,
                &negative,
                &two,
                numerator,
                half,
                r_second.reborrow(),
                &mut ops,
            )?
            else {
                return Ok(QuadraticRoot::OutsideField);
            };
            value
        }
    };
    let twice_r = ops.mul(&two, &r, p.reborrow())?;
    let s = ops.div(v, &twice_r, s_slot.reborrow())?;
    let cross = ops.mul(&twice_r, &s, q.reborrow())?;
    if !same_rational(&cross, v, cancel)? {
        return Err(invariant());
    }
    let ss = ops.mul(&s, &s, v2.reborrow())?;
    let dss = ops.mul(d, &ss, q.reborrow())?;
    let rr = ops.mul(&r, &r, p.reborrow())?;
    let constant = ops.add(&rr, &dss, norm.reborrow())?;
    if !same_rational(&constant, u, cancel)? {
        return Err(invariant());
    }
    // r 严格正。仅 s<0 时须用准确平方差判定主根的方向。
    if sign(&s) == Ordering::Less
        && sign(&ops.sub(&rr, &dss, numerator.reborrow())?) == Ordering::Less
    {
        write(&r.negated(cancel)?, &s.negated(cancel)?, output, cancel)
    } else {
        write(&r, &s, output, cancel)
    }
}

fn candidate<'o>(
    u: &RationalRef<'_, '_>,
    w: &RationalRef<'_, '_>,
    two: &RationalRef<'_, '_>,
    numerator: &mut RationalSlot<'_>,
    half: &mut RationalSlot<'_>,
    out: RationalSlot<'o>,
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<Option<RationalRef<'o, 'o>>> {
    let sum = ops.add(u, w, numerator.reborrow())?;
    if sign(&sum) != Ordering::Greater {
        return Ok(None);
    }
    let value = ops.div(&sum, two, half.reborrow())?;
    ops.sqrt(&value, out)
}

fn write<'o>(
    r: &RationalRef<'_, '_>,
    s: &RationalRef<'_, '_>,
    [nr, ns]: [RationalSlot<'o>; 2],
    cancel: CancellationToken<'_>,
) -> Result<QuadraticRoot<'o>> {
    Ok(QuadraticRoot::InField {
        rational: r.copy_to(nr, cancel)?,
        radical: s.copy_to(ns, cancel)?,
    })
}

fn invariant() -> Error {
    Error::new(ErrorCode::InternalInvariantViolation)
}
