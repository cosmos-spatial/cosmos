//! 有限个可相关有理正根的真实符号。

use crate::{
    FieldArithmetic, FieldStorage, IntegerSign, RationalRef, RationalSlot, common::observe,
    field_arithmetic::sign, field_integer, rational::accumulator::Accumulator,
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use core::cmp::Ordering;

/// 判定按掩码排列的有理系数表，在各变量取指定正平方根时的真实符号。
/// 传 k≤3 个严格正有理根内数及 2^k 个系数。根可以重复、成为有理平方或相互相关。
/// 暂存的前七槽按 4、2、1 交给各递归深度，后六槽复用做乘加；只触及到达分支。
/// L 为输入最大分量位长。最多 40 层树节点，保守位运算 O(L³)，有理暂存位数 O(L)。
/// 调用方提供已初始化独占区，各步按实际操作数受检。容量、非法输入和取消分别报错。
/// 结果不借暂存，失败暂存可脏。该运算无分配、共享写或近似比较。
pub fn multiradical_sign(
    roots: &[&RationalRef<'_, '_>],
    coefficients: &[&RationalRef<'_, '_>],
    storage: &mut FieldStorage<'_, 13>,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let (levels, products) = storage.slots.split_at_mut(7);
    sign_with_work(roots, coefficients, 3, levels, products, &mut storage.arithmetic, cancel)
}

/// @brief 求至多四个指定正实根的形式系数表的真实符号。
/// @pre 有理根内数严格为正，按根的掩码传入恰好 2^k 个规范系数。
/// @post 数值相等给出 Equal，包括根重复、根为有理平方或根彼此相关。
/// @complexity k≤4，L 为输入分量的最大位长。至多 121 次递归访问，
/// 保守位运算 O(L³)，幅值暂存 O(L) 位。
/// @thread_safety 15 个层级槽按 8、4、2、1 分区，7 个乘加槽顺序复用。
/// 短槽、取消或非法输入返回错误，失败暂存可脏。
pub fn four_radical_sign(
    roots: &[&RationalRef<'_, '_>],
    coefficients: &[&RationalRef<'_, '_>],
    storage: &mut FieldStorage<'_, 22>,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let (levels, products) = storage.slots.split_at_mut(15);
    sign_with_work(roots, coefficients, 4, levels, products, &mut storage.arithmetic, cancel)
}

fn sign_with_work(
    roots: &[&RationalRef<'_, '_>],
    coefficients: &[&RationalRef<'_, '_>],
    limit: usize,
    levels: &mut [RationalSlot<'_>],
    products: &mut [RationalSlot<'_>],
    workspace: &mut crate::RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    observe(cancel)?;
    if roots.len() > limit
        || coefficients.len() != 1 << roots.len()
        || roots.iter().any(|root| sign(root) != Ordering::Greater)
    {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    let mut ops = FieldArithmetic { workspace, cancel };
    evaluate(roots, coefficients, levels, products, &mut ops)
}

fn evaluate(
    roots: &[&RationalRef<'_, '_>],
    coefficients: &[&RationalRef<'_, '_>],
    levels: &mut [RationalSlot<'_>],
    products: &mut [RationalSlot<'_>],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<Ordering> {
    observe(ops.cancel)?;
    let Some((radicand, lower)) = roots.split_last() else {
        return Ok(sign(coefficients[0]));
    };
    let width = coefficients.len() / 2;
    let (u, v) = coefficients.split_at(width);
    let (here, deeper) = levels.split_at_mut(width);
    let s = evaluate(lower, u, deeper, products, ops)?;
    let t = evaluate(lower, v, deeper, products, ops)?;
    if s == Ordering::Equal {
        return Ok(t);
    }
    if t == Ordering::Equal || s == t {
        return Ok(s);
    }

    // U−√d V 与 U 同号且非零。平方差保留精确零，根间相关性不影响分支证明。
    let zero = field_integer(IntegerSign::Zero, &[], ops.cancel)?;
    let mut difference: [_; 8] = core::array::from_fn(|_| None);
    for (mask, out) in here.iter_mut().enumerate() {
        difference[mask] = Some(square_difference(
            lower,
            radicand,
            u,
            v,
            mask,
            out.reborrow(),
            products,
            ops,
        )?);
    }
    let refs = difference
        .each_ref()
        .map(|value| value.as_ref().unwrap_or(&zero));
    let result = evaluate(lower, &refs[..width], deeper, products, ops)?;
    Ok(if s == Ordering::Less {
        result.reverse()
    } else {
        result
    })
}

fn square_difference<'o>(
    roots: &[&RationalRef<'_, '_>],
    radicand: &RationalRef<'_, '_>,
    u: &[&RationalRef<'_, '_>],
    v: &[&RationalRef<'_, '_>],
    mask: usize,
    out: RationalSlot<'o>,
    products: &mut [RationalSlot<'_>],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<RationalRef<'o, 'o>> {
    let [a, b, product, repeated @ .., weighted] = products else {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    };
    let mut accumulator = Accumulator::new([a.reborrow(), b.reborrow()]);
    let negative_root = radicand.negated(ops.cancel)?;
    for (half, multiplier) in [(u, None), (v, Some(&negative_root))] {
        for (i, left) in half.iter().enumerate() {
            let j = i ^ mask;
            // 对称非对角项贡献两次。重复变量依 T_i²=d_i 精确约化。
            if j < i || sign(left) == Ordering::Equal || sign(half[j]) == Ordering::Equal {
                continue;
            }
            let mut pair = ops.mul(left, half[j], product.reborrow())?;
            for (axis, (root, slot)) in roots.iter().zip(repeated.iter_mut()).enumerate() {
                if i & j & (1 << axis) != 0 {
                    pair = ops.mul(&pair, root, slot.reborrow())?;
                }
            }
            let scaled;
            let pair = if let Some(scale) = multiplier {
                scaled = ops.mul(scale, &pair, weighted.reborrow())?;
                &scaled
            } else {
                &pair
            };
            accumulator.add(pair, ops)?;
            if i != j {
                accumulator.add(pair, ops)?;
            }
        }
    }
    accumulator.value(ops.cancel)?.copy_to(out, ops.cancel)
}
