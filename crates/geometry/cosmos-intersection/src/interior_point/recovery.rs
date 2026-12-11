use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{IntegerSign, QuadraticBranch, QuadraticWorkspace, RationalRef, RationalSlot,
    add_rational, div_rational, mul_rational, sub_rational};

use crate::{
    ExactCoordinate, RationalCircleInput, RationalLineInput,
    overlap_preflight::invalid, rational_steps::{calculate, constant, put, root},
};

pub(super) fn line<'o>(
    value: &RationalRef<'_, '_>, coefficient: &RationalRef<'_, '_>, divisor: &RationalRef<'_, '_>,
    line: RationalLineInput<'_, '_, '_>, output: RationalSlot<'o>,
    scratch: QuadraticWorkspace<'_>, cancel: CancellationToken<'_>,
) -> Result<ExactCoordinate<'o>> {
    let QuadraticWorkspace { comparisons: [mut c0, mut c1, ..], mut arithmetic } = scratch;
    let product = calculate(mul_rational, coefficient, value, &mut c0, &mut arithmetic, cancel)?;
    let sum = calculate(add_rational, &product, line.c, &mut c1, &mut arithmetic, cancel)?;
    let negative = sum.negated(cancel)?;
    let center = put(div_rational, &negative, divisor, output, &mut arithmetic, cancel)?;
    Ok(ExactCoordinate { center, radical: None })
}

pub(super) fn arc<'o>(
    x: &RationalRef<'_, '_>, circle: RationalCircleInput<'_, '_, '_>, positive: bool,
    center: RationalSlot<'o>, radicand: RationalSlot<'o>, scratch: QuadraticWorkspace<'_>, cancel: CancellationToken<'_>,
) -> Result<ExactCoordinate<'o>> {
    let QuadraticWorkspace { comparisons: [mut c0, mut c1, mut c2, ..], mut arithmetic } = scratch;
    let offset = calculate(sub_rational, x, circle.h, &mut c0, &mut arithmetic, cancel)?;
    let square = calculate(mul_rational, &offset, &offset, &mut c1, &mut arithmetic, cancel)?;
    let delta = put(sub_rational, circle.radius_squared, &square, radicand, &mut arithmetic, cancel)?;
    if !matches!(delta.numerator().sign(), IntegerSign::Positive) { return Err(invalid()); }
    if let Some(radius) = root(&delta, &mut c2, &mut arithmetic, cancel)? {
        let op = if positive { add_rational } else { sub_rational };
        let center = put(op, circle.k, &radius, center, &mut arithmetic, cancel)?;
        return Ok(ExactCoordinate { center, radical: None });
    }
    let (mut n, mut d) = ([0], [0]);
    let zero = constant(0, RationalSlot { numerator: &mut n, denominator: &mut d }, &mut arithmetic, cancel)?;
    let center = put(add_rational, circle.k, &zero, center, &mut arithmetic, cancel)?;
    let branch = if positive { QuadraticBranch::Positive } else { QuadraticBranch::Negative };
    Ok(ExactCoordinate { center, radical: Some((branch, delta)) })
}
