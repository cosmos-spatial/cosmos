//! 三个受检点的有理圆准入、直接成功核验与完整否定分类。

use super::{
    circle_elimination::{Rows, reduce, witness},
    circle_equations::{invariant, squared_parts, verify_circle_points},
    circle_witness::verify_circle_contradiction,
    rational_circle::rational_circle,
};
use crate::{
    ExactCircle, PointComponents, PointInput, ThreePointCircle, orientation_three_points,
    overlap_preflight::observe, point_components::decompose, point_formula::same_point,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    FieldArithmetic, FieldCell, FieldStorage, IntegerSign, RationalSlot, field_integer,
};
use core::cmp::Ordering;

/// 由三点确定唯一有理圆，或分类重复、共线、非共线实圆超域。
/// 输入先分别核共享域，之后核三个点两两不同。一般路径至多三次有理消元主元。
/// 成功直接核原点的平方距离，矛盾行组合从完整原输入回验后再按真定向分类。
/// 70 个有理槽依次是换基 4、中介 18、矩阵 24、行倍数 18、组合 6。
/// 全有理非共线快路仅用中介与算术工作槽，成功可给空证据和定向槽。
/// K 覆盖全部输入位长，保守 O(K³) 位时间、O(K) 位初始化独占存储，无分配。
/// 容量、非法点、取消和内部校验错误不返回数学结果，输入保持只读。
pub fn circle_through_three_points<'o>(
    points: [PointInput<'_, '_, '_>; 3],
    output: [RationalSlot<'o>; 3],
    evidence: [RationalSlot<'o>; 6],
    storage: &mut FieldStorage<'_, 70>,
    orientation: &mut FieldStorage<'_, 30>,
    cancel: CancellationToken<'_>,
) -> Result<ThreePointCircle<'o>> {
    observe(cancel)?;
    let candidate = solve(points, output, evidence, storage, cancel)?;
    let ThreePointCircle::OutsideDomain(witness) = candidate else {
        return Ok(candidate);
    };
    let slots: &mut [RationalSlot<'_>; 17] = (&mut storage.slots[..17])
        .try_into()
        .map_err(|_| invariant())?;
    let mut check = FieldStorage {
        slots: slots.each_mut().map(RationalSlot::reborrow),
        arithmetic: storage.arithmetic.reborrow(),
    };
    if !verify_circle_contradiction(points, witness.weights(), &mut check, cancel)? {
        return Err(invariant());
    }
    Ok(
        if orientation_three_points(points, orientation, cancel)? == Ordering::Equal {
            ThreePointCircle::Collinear(witness)
        } else {
            ThreePointCircle::OutsideDomain(witness)
        },
    )
}

fn solve<'o>(
    [p, q, r]: [PointInput<'_, '_, '_>; 3],
    output: [RationalSlot<'o>; 3],
    evidence: [RationalSlot<'o>; 6],
    storage: &mut FieldStorage<'_, 70>,
    cancel: CancellationToken<'_>,
) -> Result<ThreePointCircle<'o>> {
    let (decomp, tail) = storage.slots.split_at_mut(4);
    let (temporary, tail) = tail.split_at_mut(18);
    let (matrix, tail) = tail.split_at_mut(24);
    let (log, dual) = tail.split_at_mut(18);
    let [p0, p1, p2, ratio] = decomp else {
        return Err(invariant());
    };
    let temporary: &mut [RationalSlot<'_>; 18] = temporary.try_into().map_err(|_| invariant())?;
    let mut ops = FieldArithmetic {
        workspace: &mut storage.arithmetic,
        cancel,
    };
    let decomposed = [
        decompose(p, p0.reborrow(), ratio.reborrow(), &mut ops)?,
        decompose(q, p1.reborrow(), ratio.reborrow(), &mut ops)?,
        decompose(r, p2.reborrow(), ratio.reborrow(), &mut ops)?,
    ];
    if same_point(p, q, cancel)? || same_point(q, r, cancel)? || same_point(r, p, cancel)? {
        return Ok(ThreePointCircle::RepeatedPoint);
    }
    let mut output = Some(output);
    let verify = |circle: ExactCircle<'o>,
                  temp: &mut [RationalSlot<'_>; 18],
                  ops: &mut FieldArithmetic<'_, '_, '_>| {
        let values = (&mut temp[..9]).try_into().map_err(|_| invariant())?;
        verify_circle_points(&decomposed, circle.as_input(), values, ops)?;
        Ok(ThreePointCircle::InDomain(circle))
    };
    if decomposed.iter().all(|p| p.radicand.is_none())
        && let Some(circle) = rational_circle(
            decomposed.each_ref().map(|p| p.center),
            &mut output,
            temporary,
            &mut ops,
        )?
    {
        return verify(circle, temporary, &mut ops);
    }
    let mut rows = cells::<6, 4>(matrix);
    let mut multipliers = cells::<3, 6>(log);
    build_rows(&decomposed, &mut rows, temporary, &mut ops)?;
    let [first, second, third, ..] = temporary;
    let reduced = reduce(
        &mut rows,
        &mut multipliers,
        [first, second, third],
        &mut ops,
    )?;
    if let Some(row) = reduced.contradiction {
        let [weights] = cells::<1, 6>(dual);
        let result = witness(
            row,
            reduced.pivots,
            &multipliers,
            weights,
            [first, second],
            evidence,
            &mut ops,
        )?;
        return Ok(ThreePointCircle::OutsideDomain(result));
    }
    let [Some(i), Some(j), Some(k)] = reduced.pivots else {
        return Err(invariant());
    };
    let [d, e, f, a, b, sum, ..] = temporary;
    let solution = |row: usize, col: usize, out, ops: &mut FieldArithmetic<'_, '_, '_>| {
        ops.div(
            &rows[row][3].value(cancel)?,
            &rows[row][col].value(cancel)?,
            out,
        )
    };
    let d = solution(i, 0, d.reborrow(), &mut ops)?;
    let e = solution(j, 1, e.reborrow(), &mut ops)?;
    let f = solution(k, 2, f.reborrow(), &mut ops)?;
    let minus_two = field_integer(IntegerSign::Negative, &[2], cancel)?;
    let [h, k, rho] = output.ok_or_else(invariant)?;
    let h = ops.div(&d, &minus_two, h)?;
    let k = ops.div(&e, &minus_two, k)?;
    let h2 = ops.mul(&h, &h, a.reborrow())?;
    let k2 = ops.mul(&k, &k, b.reborrow())?;
    let normal = ops.add(&h2, &k2, sum.reborrow())?;
    let rho = ops.sub(&normal, &f, rho)?;
    verify(
        ExactCircle {
            coefficients: [h, k, rho],
        },
        temporary,
        &mut ops,
    )
}

fn cells<'s, const N: usize, const W: usize>(
    slots: &'s mut [RationalSlot<'_>],
) -> [[FieldCell<'s>; W]; N] {
    let mut iter = slots.iter_mut();
    core::array::from_fn(|_| {
        core::array::from_fn(|_| {
            FieldCell::new(iter.next().expect("消元的固定槽数已分区").reborrow())
        })
    })
}

fn build_rows(
    points: &[PointComponents<'_, '_, '_, '_>; 3],
    matrix: &mut Rows<'_>,
    [r0, r1, a, b, sum, vsum, weighted, ..]: &mut [RationalSlot<'_>; 18],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<()> {
    let unit = field_integer(IntegerSign::Positive, &[1], ops.cancel)?;
    for (i, point) in points.iter().enumerate() {
        let [n, v] = squared_parts(
            point,
            point.center,
            [r0.reborrow(), r1.reborrow()],
            [a, b, sum, vsum, weighted],
            ops,
        )?;
        let [x, y] = point.center;
        let rhs = n.into_negated();
        for (cell, value) in matrix[2 * i].iter_mut().zip([x, y, &unit, &rhs]) {
            cell.assign(value, ops.cancel)?;
        }
        if point.radicand.is_some() {
            let [u, w] = &point.coefficients;
            let [a, b, _, rhs] = &mut matrix[2 * i + 1];
            a.assign(u, ops.cancel)?;
            b.assign(w, ops.cancel)?;
            rhs.assign(&v.into_negated(), ops.cancel)?;
        }
    }
    Ok(())
}
