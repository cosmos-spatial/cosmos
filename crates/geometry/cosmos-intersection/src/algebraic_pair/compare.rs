use super::{AlgebraicCoordinateFormula, AlgebraicPointFormula};
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_numeric::{RadicalExpression, RadicalWorkspace};
use core::cmp::Ordering;

/// @brief 比较同一临时根基内的两个真实坐标。以正分母交乘，异号平方去最外根。
/// @pre 根基仅合并该两坐标使用的至多四个源根。两分母真实正，根内数真实非负。
/// @post 返回真实全序。同一值的不同表达式给出 Equal。
pub fn algebraic_coordinate_cmp(
    w: &mut RadicalWorkspace<'_, '_, '_>,
    a: AlgebraicCoordinateFormula,
    b: AlgebraicCoordinateFormula,
) -> Result<Ordering> {
    if w.sign(a.denominator)? != Ordering::Greater || w.sign(b.denominator)? != Ordering::Greater {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    let left = w.mul(a.numerator.constant, b.denominator)?;
    let right = w.mul(b.numerator.constant, a.denominator)?;
    let constant = w.sub(left, right)?;
    let weight = w.mul(a.numerator.weight, b.denominator)?;
    let right = w.mul(b.numerator.weight, a.denominator)?;
    let zero = w.integer(0)?;
    let negative = w.sub(zero, right)?;
    w.sign_two_roots(RadicalExpression { constant, weight, ..a.numerator }, negative, b.numerator.radicand)
}

/// @brief 两轴真实字典序。坐标使用同一已合并的局部根基。
pub fn algebraic_point_cmp(
    w: &mut RadicalWorkspace<'_, '_, '_>,
    a: AlgebraicPointFormula,
    b: AlgebraicPointFormula,
) -> Result<Ordering> {
    let x = algebraic_coordinate_cmp(w, a.0[0], b.0[0])?;
    if x == Ordering::Equal { algebraic_coordinate_cmp(w, a.0[1], b.0[1]) } else { Ok(x) }
}
