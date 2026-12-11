//! 从原点重建全部行核验矛盾组合，独立于消元与倍数日志。

use super::circle_equations::squared_parts;
use crate::{
    PointInput,
    overlap_preflight::observe,
    point_components::decompose,
    point_formula::{same_point, zero},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    FieldArithmetic, FieldCell, FieldStorage, IntegerSign, RationalRef, field_integer,
};

/// 重验完整矛盾组合 wᵀM=0 且 wᵀb≠0。
/// w 按三点的常数、根式行定序。纯有理点的根式行权重须为零，重复点的组合不接纳。
/// 不使用已消元矩阵、主元记录和生产者身份。只验证数值矛盾，不签发 Checker 结论。
/// K 为输入实际最大位长，保守 O(K³) 位时间和 O(K) 位独占暂存。
pub fn verify_circle_contradiction(
    points: [PointInput<'_, '_, '_>; 3],
    weights: [&RationalRef<'_, '_>; 6],
    storage: &mut FieldStorage<'_, 17>,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    observe(cancel)?;
    let [
        p0,
        p1,
        p2,
        ratio,
        r0,
        r1,
        a,
        b,
        sum,
        vsum,
        weighted,
        s0,
        s1,
        s2,
        s3,
        prod,
        acc,
    ] = &mut storage.slots;
    let mut ops = FieldArithmetic {
        workspace: &mut storage.arithmetic,
        cancel,
    };
    let [p, q, r] = points;
    let decomposed = [
        decompose(p, p0.reborrow(), ratio.reborrow(), &mut ops)?,
        decompose(q, p1.reborrow(), ratio.reborrow(), &mut ops)?,
        decompose(r, p2.reborrow(), ratio.reborrow(), &mut ops)?,
    ];
    if same_point(p, q, cancel)? || same_point(q, r, cancel)? || same_point(r, p, cancel)? {
        return Ok(false);
    }
    let unit = field_integer(IntegerSign::Positive, &[1], cancel)?;
    let z = field_integer(IntegerSign::Zero, &[], cancel)?;
    let mut totals = [s0, s1, s2, s3].map(|slot| FieldCell::new(slot.reborrow()));
    for (i, point) in decomposed.iter().enumerate() {
        if point.radicand.is_none() && !zero(weights[2 * i + 1]) {
            return Ok(false);
        }
        let [n, v] = squared_parts(
            point,
            point.center,
            [r0.reborrow(), r1.reborrow()],
            [a, b, sum, vsum, weighted],
            &mut ops,
        )?;
        // 系数列与常数列都重新绑定原坐标与真实分解，累积所有有权重的原始行。
        let rhs = n.into_negated();
        let vrhs = v.into_negated();
        let [x, y] = point.center;
        let [u, v] = &point.coefficients;
        for (w, values) in [
            (weights[2 * i], [x, y, &unit, &rhs]),
            (weights[2 * i + 1], [u, v, &z, &vrhs]),
        ] {
            if zero(w) {
                continue;
            }
            for (total, value) in totals.iter_mut().zip(values) {
                if zero(value) {
                    continue;
                }
                let product = ops.mul(w, value, prod.reborrow())?;
                let sum = ops.add(&total.value(cancel)?, &product, acc.reborrow())?;
                total.assign(&sum, cancel)?;
            }
        }
    }
    let [a, b, c, rhs] = &totals;
    Ok(zero(&a.value(cancel)?)
        && zero(&b.value(cancel)?)
        && zero(&c.value(cancel)?)
        && !zero(&rhs.value(cancel)?))
}
