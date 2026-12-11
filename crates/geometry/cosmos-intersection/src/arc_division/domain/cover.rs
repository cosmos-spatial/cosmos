//! 源绑定和两轴有理覆盖的直接回验。

use super::super::{
    arc,
    complex_table::{array_mut, slots},
    short,
};
use super::{
    axis_series::{emit, emit_orbit, radius_power},
    conjugate_quartic::quartic,
    orbit,
    source_product::{ArcRatioExponent, exponents, with_product},
};
use crate::QualifiedFragment;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{FieldCell, FieldStorage, RationalRef, same_rational};
use cosmos_polynomial::Polynomial;

/// 从绑定的已检圆弧和严格内部既约比例生成两轴覆盖 Hx、Hy。
/// @pre 输出各至少 4b+1 槽，系数为相对圆心的坐标。各数值槽须独占、已初始化。
/// @post 两轴都恰为 4b 次，首项严格非零。失败后的半写入系数没有完整覆盖资格。
/// @complexity O(log b) 次有限复乘、O(b) 次系数更新；只写两个最终稠密输出。
/// 暂存先计算一次原端点复幂。相同真实域的两非有理端点仍各用一个形式变元。
pub fn derive_arc_axis_cover(
    source: QualifiedFragment<'_, '_, '_>,
    ratio: &RationalRef<'_, '_>,
    output: [&mut Polynomial<'_>; 2],
    storage: &mut FieldStorage<'_, 141>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let exponent = exponents(ratio, cancel)?;
    derive(source, &exponent, output, storage, cancel)
}

/// 重新以实际原弧、比例形成两轴，并逐项核给定来源多项式。读取的系数按原公式精确相等。
/// 只验证坐标覆盖，不发出分点域内或域外结论。预备两个与源表独立的重算输出区。
pub fn verify_arc_axis_cover(
    source: QualifiedFragment<'_, '_, '_>,
    ratio: &RationalRef<'_, '_>,
    supplied: [&Polynomial<'_>; 2],
    [x, y]: [&mut Polynomial<'_>; 2],
    storage: &mut FieldStorage<'_, 141>,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    let exponent = exponents(ratio, cancel)?;
    arc(source)?;
    for h in supplied {
        if h.len(cancel)? != exponent.coefficients {
            return Ok(false);
        }
    }
    derive(source, &exponent, [x, y], storage, cancel)?;
    for (actual, expected) in supplied.into_iter().zip([&*x, &*y]) {
        for i in 0..exponent.coefficients {
            if !same_rational(
                &actual.coefficient(i, cancel)?,
                &expected.coefficient(i, cancel)?,
                cancel,
            )? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

pub(super) fn derive(
    source: QualifiedFragment<'_, '_, '_>,
    exponent: &ArcRatioExponent,
    [x, y]: [&mut Polynomial<'_>; 2],
    storage: &mut FieldStorage<'_, 141>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    visit_source_axes(
        source,
        exponent,
        x,
        Some(y),
        storage,
        false,
        cancel,
        |_, _| Ok(false),
    )?;
    Ok(())
}

/// 一次计算来源复幂，顺序输出并消费两轴。没有独立 Y 表时复用同一稠密区。
/// 一轴的消费者确认结束条件后，另一轴的系数和低次候选均不生成。
pub(super) fn visit_source_axes(
    source: QualifiedFragment<'_, '_, '_>,
    exponent: &ArcRatioExponent,
    x: &mut Polynomial<'_>,
    mut y: Option<&mut Polynomial<'_>>,
    storage: &mut FieldStorage<'_, 141>,
    reduce: bool,
    cancel: CancellationToken<'_>,
    mut visit: impl FnMut(usize, &Polynomial<'_>) -> Result<bool>,
) -> Result<bool> {
    let source = arc(source)?;
    if (!reduce && x.capacity() < exponent.coefficients)
        || y.as_ref()
            .is_some_and(|h| h.capacity() < exponent.coefficients)
    {
        return Err(short());
    }
    let (product, work) = storage.slots.split_at_mut(90);
    let (coefficients, work) = work.split_at_mut(4);
    let (quartic_work, work) = work.split_at_mut(28);
    let (radius, work) = work.split_at_mut(2);
    let mut product = FieldStorage {
        slots: slots(product)?,
        arithmetic: storage.arithmetic.reborrow(),
    };
    let radius_squared = source.circle.radius_squared;
    let [power, tmp] = array_mut(radius)?;
    with_product(
        &source,
        exponent,
        &mut product,
        reduce,
        cancel,
        |c, roots, ops| {
            let mut power = FieldCell::new(power.reborrow());
            radius_power(radius_squared, exponent.b, &mut power, tmp, ops)?;
            let power = power.value(cancel)?;
            let y_image = if exponent.b & 1 == 0 { &c.re } else { &c.im };
            for (i, (column, negate)) in [(&c.re, false), (y_image, exponent.b & 2 != 0)]
                .into_iter()
                .enumerate()
            {
                let active = if reduce {
                    orbit::single(column, roots.len(), cancel)?
                } else {
                    None
                };
                let mut consume = |axis: &mut Polynomial<'_>| {
                    if let Some(mask) = active {
                        emit_orbit(
                            axis,
                            exponent.b,
                            radius_squared,
                            &power,
                            column,
                            negate,
                            roots,
                            mask,
                            array_mut(work)?,
                            ops,
                        )?;
                    } else {
                        let g = quartic(
                            column,
                            negate,
                            roots,
                            slots(coefficients)?,
                            array_mut(quartic_work)?,
                            ops,
                        )?;
                        emit(
                            axis,
                            exponent.b,
                            radius_squared,
                            &power,
                            g.each_ref(),
                            array_mut(work)?,
                            ops,
                        )?;
                    }
                    visit(i, axis)
                };
                let stop = if let (1, Some(y)) = (i, y.as_deref_mut()) {
                    consume(y)?
                } else {
                    consume(x)?
                };
                if stop {
                    return Ok(true);
                }
            }
            Ok(false)
        },
    )
}
