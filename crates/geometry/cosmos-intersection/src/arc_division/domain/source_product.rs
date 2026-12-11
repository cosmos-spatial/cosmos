//! 由实际源端点形成共轭坐标覆盖使用的复数幂。

use super::super::{
    ArcInput,
    complex_table::{ComplexTable, array_mut},
    short,
};
use crate::{overlap_preflight::observe, point_components::decompose};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign, NaturalRef, RationalRef, RationalSlot,
    field_integer, same_rational,
};

pub(super) struct ArcRatioExponent {
    pub a: usize,
    pub b: usize,
    pub coefficients: usize,
}

/// 计算严格内部既约比例的两条覆盖多项式各自所需的系数槽数 4b+1。
/// 正分母与既约资格由 RationalRef 保证。长度超出容量单独报告。
/// 位长不超过平台索引后才逐字读取。只读、O(1) 控制空间，无申请。
pub fn arc_axis_coefficient_count(
    ratio: &RationalRef<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    Ok(exponents(ratio, cancel)?.coefficients)
}

pub(super) fn exponents(
    ratio: &RationalRef<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<ArcRatioExponent> {
    observe(cancel)?;
    let a = ratio.numerator();
    let b = ratio.denominator();
    if !matches!(a.sign(), IntegerSign::Positive)
        || cosmos_numeric::compare_natural(a.magnitude(), b, cancel)? != core::cmp::Ordering::Less
    {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    let a = index(a.magnitude())?;
    let b = index(b)?;
    let coefficients = b
        .checked_mul(4)
        .and_then(|n| n.checked_add(1))
        .ok_or_else(short)?;
    Ok(ArcRatioExponent { a, b, coefficients })
}

fn index(n: &NaturalRef<'_>) -> Result<usize> {
    if n.bit_len() > u64::from(usize::BITS) {
        return Err(short());
    }
    let value = n
        .limbs()
        .iter()
        .rev()
        .fold(0u64, |value, &word| (value << 32) | u64::from(word));
    usize::try_from(value).map_err(|_| short())
}

/// 由实际相对端点形成 c=u^(b−a)v^a。
/// 完整覆盖保留两个端点各自的形式变量。内部覆盖可在正有理换基因子成立时合并。
/// 90 个有理槽为换基与偏移 4、五组复数表 80、乘积暂存 6。
/// 幂仅做 O(log b) 次复乘，系数高度可随 b 增长。只在回调内读取根基及结果。
pub(super) fn with_product<R>(
    arc: &ArcInput<'_, '_, '_>,
    exponent: &ArcRatioExponent,
    workspace: &mut FieldStorage<'_, 90>,
    reduce: bool,
    cancel: CancellationToken<'_>,
    use_product: impl FnOnce(
        &ComplexTable<'_>,
        &[&RationalRef<'_, '_>],
        &mut FieldArithmetic<'_, '_, '_>,
    ) -> Result<R>,
) -> Result<R> {
    let (inputs, rest) = workspace.slots.split_at_mut(4);
    let (tables, products) = rest.split_at_mut(80);
    let (tables, staging) = tables.split_at_mut(64);
    let [u_factor, v_factor, ratio, offset] = array_mut(inputs)?;
    let mut ops = FieldArithmetic {
        workspace: &mut workspace.arithmetic,
        cancel,
    };
    let [start, end] = arc.endpoints;
    let u = decompose(start, u_factor.reborrow(), ratio.reborrow(), &mut ops)?;
    let v = decompose(end, v_factor.reborrow(), ratio.reborrow(), &mut ops)?;
    let zero = field_integer(IntegerSign::Zero, &[], cancel)?;
    let mut roots = [&zero; 2];
    let mut k = 0;
    let mut masks = [&u, &v].map(|point| {
        if let Some(d) = point.radicand {
            roots[k] = d;
            k += 1;
            1 << (k - 1)
        } else {
            0
        }
    });
    let mut factor = None;
    if reduce && let (Some(d), Some(e)) = (u.radicand, v.radicand) {
        if same_rational(d, e, cancel)? {
            k = 1;
        } else {
            // rebase 的准确商和两整数根余数核对已证明 factor²d=e。
            factor = ops.rebase(e, d, staging[0].reborrow(), ratio.reborrow())?;
            if factor.is_some() {
                k = 1;
            }
        }
        if k == 1 {
            masks[1] = 1;
        }
    }
    let roots = &roots[..k];
    let mut chunks = tables.chunks_exact_mut(16);
    let mut new = || ComplexTable::new(chunks.next().expect("五组复数表已完整分区"), k);
    let [mut start, mut end, mut first, mut second] = [new()?, new()?, new()?, new()?];
    let center = [arc.circle.h, arc.circle.k];
    start.point(&u, center, masks[0], false, offset, &mut ops)?;
    end.point(&v, center, masks[1], false, offset, &mut ops)?;
    if let Some(factor) = &factor {
        for (column, value) in [&mut end.re, &mut end.im].into_iter().zip(&v.coefficients) {
            let coefficient = ops.mul(value, factor, offset.reborrow())?;
            column.set(1, &coefficient, cancel)?;
        }
    }
    let mut stage = ComplexTable::new(staging, k)?;
    let products = array_mut(products)?;
    power(
        &start,
        exponent.b - exponent.a,
        roots,
        &mut first,
        &mut stage,
        products,
        &mut ops,
    )?;
    power(
        &end,
        exponent.a,
        roots,
        &mut second,
        &mut stage,
        products,
        &mut ops,
    )?;
    start.multiply(&first, &second, roots, products, &mut ops)?;
    use_product(&start, roots, &mut ops)
}

fn power<'s>(
    base: &ComplexTable<'_>,
    exponent: usize,
    roots: &[&RationalRef<'_, '_>],
    value: &mut ComplexTable<'s>,
    next: &mut ComplexTable<'s>,
    work: &mut [RationalSlot<'_>; 6],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<()> {
    value.copy_from(base, ops.cancel)?;
    // 两个指数都严格正，读去掉最高 1 的二进制后缀。
    for bit in (0..usize::BITS - 1 - exponent.leading_zeros()).rev() {
        observe(ops.cancel)?;
        next.multiply(value, value, roots, work, ops)?;
        core::mem::swap(value, next);
        if exponent & (1 << bit) != 0 {
            next.multiply(value, base, roots, work, ops)?;
            core::mem::swap(value, next);
        }
    }
    Ok(())
}
