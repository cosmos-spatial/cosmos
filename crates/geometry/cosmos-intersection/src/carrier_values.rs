//! 可重借的有理载体数值组。

use crate::{RationalCircleInput, RationalLineInput, point_formula::zero};
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_numeric::{FieldArithmetic, IntegerSign, RationalRef, RationalSlot, field_integer};

/// 以首个非零法向分量规范为一的精确有理直线方程。
pub struct ExactLine<'o> {
    pub(crate) coefficients: [RationalRef<'o, 'o>; 3],
}

impl<'o> ExactLine<'o> {
    /// 直接重借为有理直线载体，系数有效期不超过当前借用。
    pub fn as_input(&self) -> RationalLineInput<'_, 'o, 'o> {
        let [a, b, c] = &self.coefficients;
        RationalLineInput { a, b, c }
    }
}

/// 以有理圆心与严格正的有理平方半径定义的精确圆。
pub struct ExactCircle<'o> {
    pub(crate) coefficients: [RationalRef<'o, 'o>; 3],
}

impl<'o> ExactCircle<'o> {
    /// 直接重借为有理圆载体，系数有效期不超过当前借用。
    pub fn as_input(&self) -> RationalCircleInput<'_, 'o, 'o> {
        let [h, k, radius_squared] = &self.coefficients;
        RationalCircleInput {
            h,
            k,
            radius_squared,
        }
    }
}

/// 有理方程规范为首个非零法向分量等于一。前件为非零法向。
pub(crate) fn normalize_line<'o>(
    x: &RationalRef<'_, '_>,
    y: &RationalRef<'_, '_>,
    c: &RationalRef<'_, '_>,
    [a, b, out_c]: [RationalSlot<'o>; 3],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<ExactLine<'o>> {
    let unit = field_integer(IntegerSign::Positive, &[1], ops.cancel)?;
    if zero(x) && zero(y) {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let pivot = if zero(x) { y } else { x };
    let constant = ops.div(c, pivot, out_c)?;
    let [a, b] = if zero(x) {
        [x.copy_to(a, ops.cancel)?, unit.copy_to(b, ops.cancel)?]
    } else {
        [unit.copy_to(a, ops.cancel)?, ops.div(y, pivot, b)?]
    };
    Ok(ExactLine {
        coefficients: [a, b, constant],
    })
}
