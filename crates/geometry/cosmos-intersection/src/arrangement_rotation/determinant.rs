use super::affine;
use crate::{
    CanonicalCarrier::{self, Circle, Line},
    PointInput, RationalLineInput, event_merge::compare::Comparison,
    rational_steps::calculate, segment_workspace::comparison, storage::slots,
};
use cosmos_foundation::Result;
use cosmos_numeric::{IntegerSign, QuadraticWorkspace, mul_rational, sub_rational};
use core::cmp::Ordering;

/// @brief 对同一精确 P 处两个非零切向的基向量求行列式符号。
/// 基向量按载体类型分别取 (B,−A) 或 J(P−C)，两侧定向由调用者应用。
/// 圆/圆的二次项在同一 P 抵消，移原点到左圆心后只含两个坐标差。
/// 固定次有理操作及根式比较，时间 O(L³)，独占工作 O(L) 位，无近似。
pub(super) fn sign(
    left: CanonicalCarrier<'_, '_, '_>,
    right: CanonicalCarrier<'_, '_, '_>,
    point: PointInput<'_, '_, '_>,
    scratch: &mut [u32],
    limbs: usize,
    cmp: &mut Comparison<'_, '_>,
) -> Result<Ordering> {
    match (left, right) {
        (Line(l), Line(r)) => lines(l, r, cmp),
        (Line(l), Circle(r)) => affine::difference(point, [l.b, l.a], [r.h, r.k], scratch, limbs, cmp),
        (Circle(l), Line(r)) => {
            Ok(affine::difference(point, [r.b, r.a], [l.h, l.k], scratch, limbs, cmp)?.reverse())
        }
        (Circle(l), Circle(r)) => {
            let (weights, scratch) = scratch.split_at_mut(4 * limbs);
            let [mut x, mut y] = slots::<2>(weights, limbs);
            let (a, b) = {
                let mut work = comparison(cmp.workspace, cmp.capacity).arithmetic;
                let a = calculate(sub_rational, l.k, r.k, &mut x, &mut work, cmp.cancel)?;
                let b = calculate(sub_rational, l.h, r.h, &mut y, &mut work, cmp.cancel)?;
                (a, b)
            };
            affine::difference(point, [&a, &b], [l.h, l.k], scratch, limbs, cmp)
        }
    }
}

fn lines(
    left: RationalLineInput<'_, '_, '_>,
    right: RationalLineInput<'_, '_, '_>,
    cmp: &mut Comparison<'_, '_>,
) -> Result<Ordering> {
    let QuadraticWorkspace {
        comparisons: [mut p, mut q, mut det, ..],
        mut arithmetic,
    } = comparison(cmp.workspace, cmp.capacity);
    let p = calculate(mul_rational, left.a, right.b, &mut p, &mut arithmetic, cmp.cancel)?;
    let q = calculate(mul_rational, left.b, right.a, &mut q, &mut arithmetic, cmp.cancel)?;
    let det = calculate(sub_rational, &p, &q, &mut det, &mut arithmetic, cmp.cancel)?;
    Ok(integer_order(det.numerator().sign()))
}

pub(super) fn integer_order(sign: IntegerSign) -> Ordering {
    match sign {
        IntegerSign::Negative => Ordering::Less,
        IntegerSign::Zero => Ordering::Equal,
        IntegerSign::Positive => Ordering::Greater,
    }
}
