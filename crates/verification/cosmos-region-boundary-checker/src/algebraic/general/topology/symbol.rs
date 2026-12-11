use cosmos_foundation::Result;
use cosmos_intersection::algebraic_pair::AlgebraicCoordinateFormula;
use cosmos_numeric::{RadicalExpression, RadicalWorkspace};
use core::cmp::Ordering;

/// 局部共同外根下的两个系数行。正的公共分母由调用者负责。
pub(super) type Terms = [usize; 2];

pub(super) fn difference(
    w: &mut RadicalWorkspace<'_, '_, '_>, p: AlgebraicCoordinateFormula, constant: usize,
) -> Result<Terms> {
    let offset = w.mul(constant,p.denominator)?;
    Ok([w.sub(p.numerator.constant,offset)?, p.numerator.weight])
}

pub(super) fn sign(w: &mut RadicalWorkspace<'_, '_, '_>, [constant,weight]: Terms, radicand: usize) -> Result<Ordering> {
    w.sign_expression(RadicalExpression { constant, weight, radicand })
}

pub(super) fn product(
    w: &mut RadicalWorkspace<'_, '_, '_>, [a,b]: Terms, [c,d]: Terms, radicand: usize,
) -> Result<Terms> {
    let ac = w.mul(a,c)?;
    let bd = w.mul(b,d)?;
    let scaled = w.mul(bd,radicand)?;
    let ad = w.mul(a,d)?;
    let bc = w.mul(b,c)?;
    Ok([w.add(ac,scaled)?,w.add(ad,bc)?])
}

pub(super) fn negative(w: &mut RadicalWorkspace<'_, '_, '_>, [constant,weight]: Terms) -> Result<Terms> {
    let zero = w.integer(0)?;
    Ok([w.sub(zero,constant)?,w.sub(zero,weight)?])
}

pub(super) fn sub(w: &mut RadicalWorkspace<'_, '_, '_>, a: Terms, b: Terms) -> Result<Terms> {
    Ok([w.sub(a[0],b[0])?,w.sub(a[1],b[1])?])
}
