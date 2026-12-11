//! 半圆处理、同域复乘及中点数域分派。

use super::{
    ArcInput,
    complex_table::{ComplexTable, array_mut},
    midpoint_coordinates::reverse_branch,
    midpoint_field::from_product,
};
use crate::{ArcDirection, ExactCoordinate, ExactPoint, point_components::decompose};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    FieldArithmetic, IntegerSign, QuadraticBranch, QuadraticRef, RationalRef, RationalSlot,
    RationalWorkspace, same_rational,
};

pub(super) fn relative<'o>(
    input: &ArcInput<'_, '_, '_>,
    output: [[RationalSlot<'o>; 2]; 2],
    values: &mut [RationalSlot<'_>; 21],
    storage: &mut [RationalSlot<'_>],
    arithmetic: &mut RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<Option<(ExactPoint<'o>, bool)>> {
    let (initial, values) = values.split_at_mut(5);
    let [p_factor, q_factor, ratio, scale, offset] = array_mut(initial)?;
    let [p, q] = input.endpoints;
    let center = [input.circle.h, input.circle.k];
    let mut ops = FieldArithmetic {
        workspace: arithmetic,
        cancel,
    };
    if opposite(p.x, q.x, center[0], [ratio, scale], &mut ops)?
        && opposite(p.y, q.y, center[1], [ratio, scale], &mut ops)?
    {
        let clockwise = matches!(input.direction, ArcDirection::Clockwise);
        let [x, y] = output;
        // 逆时针 J(x,y)=(-y,x)，顺时针使用相反的旋向。
        let x = rotate_axis(p.y, center[1], !clockwise, x, &mut ops)?;
        let y = rotate_axis(p.x, center[0], clockwise, y, &mut ops)?;
        return Ok(Some((ExactPoint { x, y }, true)));
    }
    let p = decompose(p, p_factor.reborrow(), ratio.reborrow(), &mut ops)?;
    let q = decompose(q, q_factor.reborrow(), ratio.reborrow(), &mut ops)?;
    let mut factor = None;
    if let (Some(d), Some(e)) = (p.radicand, q.radicand)
        && !same_rational(d, e, cancel)?
    {
        let Some(k) = ops.rebase(e, d, scale.reborrow(), ratio.reborrow())? else {
            // AI 的跨二次域分支，证明中点整点域超出当前支持范围。
            return Ok(None);
        };
        factor = Some(k);
    }
    let basis = p.radicand.or(q.radicand);
    let roots = basis.as_slice();
    let k = roots.len();
    let (complex, rest) = storage.split_at_mut(48);
    let (products, sqrt) = rest.split_at_mut(6);
    let mut tables = complex.chunks_exact_mut(16);
    let mut make = || ComplexTable::new(tables.next().expect("三组构造复坐标已分区"), k);
    let [mut a, mut b, mut product] = [make()?, make()?, make()?];
    a.point(
        &p,
        center,
        usize::from(p.radicand.is_some()),
        false,
        offset,
        &mut ops,
    )?;
    b.point(
        &q,
        center,
        usize::from(q.radicand.is_some()),
        false,
        offset,
        &mut ops,
    )?;
    if let Some(factor) = &factor {
        for (table, coefficient) in [&mut b.re, &mut b.im].into_iter().zip(&q.coefficients) {
            let value = ops.mul(coefficient, factor, offset.reborrow())?;
            table.set(1, &value, cancel)?;
        }
    }
    product.multiply(&a, &b, roots, array_mut(products)?, &mut ops)?;
    Ok(from_product(
        &product,
        input.circle.radius_squared,
        basis,
        output,
        array_mut(values)?,
        array_mut(sqrt)?,
        &mut ops,
    )?
    .map(|point| (point, false)))
}

fn opposite(
    p: &QuadraticRef<'_, '_, '_>,
    q: &QuadraticRef<'_, '_, '_>,
    c: &RationalRef<'_, '_>,
    [a, b]: [&mut RationalSlot<'_>; 2],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<bool> {
    let cancel = ops.cancel;
    match (p.sign(), q.sign(), p.radicand(), q.radicand()) {
        (IntegerSign::Zero, IntegerSign::Zero, None, None) => (),
        (IntegerSign::Positive, IntegerSign::Negative, Some(x), Some(y))
        | (IntegerSign::Negative, IntegerSign::Positive, Some(x), Some(y))
            if same_rational(x, y, cancel)? =>
        {
            ()
        }
        _ => return Ok(false),
    }
    let left = ops.sub(p.center(), c, a.reborrow())?;
    let right = ops.sub(c, q.center(), b.reborrow())?;
    same_rational(&left, &right, cancel)
}

fn rotate_axis<'o>(
    value: &QuadraticRef<'_, '_, '_>,
    center: &RationalRef<'_, '_>,
    flip: bool,
    [c, r]: [RationalSlot<'o>; 2],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<ExactCoordinate<'o>> {
    let offset = if flip {
        ops.sub(center, value.center(), c)?
    } else {
        ops.sub(value.center(), center, c)?
    };
    let radical = value
        .radicand()
        .map(|d| -> Result<_> {
            let root = if matches!(value.sign(), IntegerSign::Positive) {
                QuadraticBranch::Positive
            } else {
                QuadraticBranch::Negative
            };
            Ok((
                if flip { reverse_branch(root) } else { root },
                d.copy_to(r, ops.cancel)?,
            ))
        })
        .transpose()?;
    Ok(ExactCoordinate {
        center: offset,
        radical,
    })
}
