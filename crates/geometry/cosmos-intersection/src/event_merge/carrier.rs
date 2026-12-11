use super::compare::Comparison;
use crate::{
    CanonicalCarrier, PrimitiveFragment, RationalLineInput, rational_steps::calculate, segment_order::scalar,
    segment_workspace::comparison,
};
use cosmos_foundation::Result;
use cosmos_numeric::{IntegerSign, QuadraticRef, QuadraticWorkspace, RationalRef, mul_rational};
use core::cmp::Ordering;

/// 同一载体具有相同的排序键。直线按非零法向分量选射影坐标，圆以三个有理数比较。
/// 工作幅值复用比较槽；每步只乘两个实际载体值，许可 2H+1。
pub(crate) fn compare_carriers(
    left: PrimitiveFragment<'_, '_, '_>,
    right: PrimitiveFragment<'_, '_, '_>,
    cmp: &mut Comparison<'_, '_>,
) -> Result<Ordering> {
    compare_carrier_values(left.into(), right.into(), cmp)
}

pub(crate) fn compare_carrier_values(
    left: CanonicalCarrier<'_, '_, '_>,
    right: CanonicalCarrier<'_, '_, '_>,
    cmp: &mut Comparison<'_, '_>,
) -> Result<Ordering> {
    use CanonicalCarrier::{Circle, Line};
    match (left, right) {
        (Line(left), Line(right)) => line_order(left, right, cmp),
        (Circle(left), Circle(right)) => {
            for (l, r) in [
                (left.h, right.h),
                (left.k, right.k),
                (left.radius_squared, right.radius_squared),
            ] {
                let order = scalar(
                    &QuadraticRef::rational(l),
                    &QuadraticRef::rational(r),
                    cmp.workspace,
                    cmp.capacity,
                    cmp.cancel,
                )?;
                if order != Ordering::Equal {
                    return Ok(order);
                }
            }
            Ok(Ordering::Equal)
        }
        (Line(_), Circle(_)) => Ok(Ordering::Less),
        (Circle(_), Line(_)) => Ok(Ordering::Greater),
    }
}

fn line_order(
    l: RationalLineInput<'_, '_, '_>,
    r: RationalLineInput<'_, '_, '_>,
    cmp: &mut Comparison<'_, '_>,
) -> Result<Ordering> {
    let left_zero = matches!(l.a.numerator().sign(), IntegerSign::Zero);
    let right_zero = matches!(r.a.numerator().sign(), IntegerSign::Zero);
    match left_zero.cmp(&right_zero) {
        Ordering::Equal if left_zero => ratio_order(l.c, l.b, r.c, r.b, cmp),
        Ordering::Equal => {
            let slope = ratio_order(l.b, l.a, r.b, r.a, cmp)?;
            if slope == Ordering::Equal {
                ratio_order(l.c, l.a, r.c, r.a, cmp)
            } else {
                Ok(slope)
            }
        }
        order => Ok(order),
    }
}

fn ratio_order(
    ln: &RationalRef<'_, '_>,
    ld: &RationalRef<'_, '_>,
    rn: &RationalRef<'_, '_>,
    rd: &RationalRef<'_, '_>,
    cmp: &mut Comparison<'_, '_>,
) -> Result<Ordering> {
    let QuadraticWorkspace {
        comparisons: [mut left, mut right, ..],
        mut arithmetic,
    } = comparison(cmp.workspace, cmp.capacity);
    let l = calculate(mul_rational, ln, rd, &mut left, &mut arithmetic, cmp.cancel)?;
    let r = calculate(
        mul_rational,
        rn,
        ld,
        &mut right,
        &mut arithmetic,
        cmp.cancel,
    )?;
    let cap = cmp.capacity.workspace_capacity();
    let order =
        cosmos_numeric::compare_rational(&l, &r, arithmetic.r0, arithmetic.r1, cap, cap, cmp.cancel)?;
    // 乘两个分母的积时，异号会反转序；等式对任何非零倍数都不变。
    let left_negative = matches!(ld.numerator().sign(), IntegerSign::Negative);
    let right_negative = matches!(rd.numerator().sign(), IntegerSign::Negative);
    Ok(if left_negative == right_negative {
        order
    } else {
        order.reverse()
    })
}
