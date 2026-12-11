//! 有理圆心及受检一点的有理平方半径准入。

use super::circle_equations::{invariant, shifted};
use crate::{
    CenterPointCircle, ExactCircle, PointInput, overlap_preflight::observe,
    point_components::decompose, point_formula::zero,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign, RationalRef, RationalSlot, field_integer,
    same_rational,
};

/// 对给定的有理圆心及一点，核实共享点域并分离精确平方距离。
/// 根项系数非零返回数学否定以及可回核的有理系数，距离为零单独分类。
/// 成功只借三个输出，顺序为 x、y、平方半径。否定时证据写入第三输出。
/// K 为实际最大规范分量位长，保守 O(K³) 位时间、O(K) 位初始化独占暂存。
/// 无分配，非法点、容量和取消不成为数学否定。
pub fn circle_from_center_point<'o>(
    center: [&RationalRef<'_, '_>; 2],
    point: PointInput<'_, '_, '_>,
    [h, k, rho]: [RationalSlot<'o>; 3],
    storage: &mut FieldStorage<'_, 11>,
    cancel: CancellationToken<'_>,
) -> Result<CenterPointCircle<'o>> {
    observe(cancel)?;
    let [factor, ratio, r0, r1, x, y, a, b, sum, vsum, weighted] = &mut storage.slots;
    let mut ops = FieldArithmetic {
        workspace: &mut storage.arithmetic,
        cancel,
    };
    let p = decompose(point, factor.reborrow(), ratio.reborrow(), &mut ops)?;
    let [n, v] = shifted(
        &p,
        center,
        [r0.reborrow(), r1.reborrow()],
        [x, y, a, b, sum, vsum, weighted],
        &mut ops,
    )?;
    if !zero(&v) {
        return Ok(CenterPointCircle::OutsideDomain {
            radical_coefficient: v.copy_to(rho, cancel)?,
        });
    }
    match n.numerator().sign() {
        IntegerSign::Zero => Ok(CenterPointCircle::ZeroRadius),
        IntegerSign::Negative => Err(invariant()),
        IntegerSign::Positive => Ok(CenterPointCircle::InDomain(ExactCircle {
            coefficients: [
                center[0].copy_to(h, cancel)?,
                center[1].copy_to(k, cancel)?,
                n.copy_to(rho, cancel)?,
            ],
        })),
    }
}

/// 从原输入独立恢复 2(ax−h)vx + 2(ay−k)vy，核实声明的非零根项系数。
/// 只确认局部数值否定关系，非法输入、容量及取消沿原语传播。
pub fn verify_center_point_circle_denial(
    [h, k]: [&RationalRef<'_, '_>; 2],
    point: PointInput<'_, '_, '_>,
    witness: &RationalRef<'_, '_>,
    storage: &mut FieldStorage<'_, 9>,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    observe(cancel)?;
    let [factor, ratio, a, b, x, y, xx, yy, sum] = &mut storage.slots;
    let mut ops = FieldArithmetic {
        workspace: &mut storage.arithmetic,
        cancel,
    };
    let p = decompose(point, factor.reborrow(), ratio.reborrow(), &mut ops)?;
    if p.radicand.is_none() || zero(witness) {
        return Ok(false);
    }
    let dx = ops.sub(p.center[0], h, a.reborrow())?;
    let dy = ops.sub(p.center[1], k, b.reborrow())?;
    let [vx, vy] = &p.coefficients;
    let u = ops.mul(&dx, vx, x.reborrow())?;
    let v = ops.mul(&dy, vy, y.reborrow())?;
    let two = field_integer(IntegerSign::Positive, &[2], cancel)?;
    let first = ops.mul(&u, &two, xx.reborrow())?;
    let second = ops.mul(&v, &two, yy.reborrow())?;
    let check = ops.add(&first, &second, sum.reborrow())?;
    same_rational(&check, witness, cancel)
}
