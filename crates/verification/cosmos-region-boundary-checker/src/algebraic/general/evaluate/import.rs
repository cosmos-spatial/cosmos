use super::ValueRef;
use crate::error::capacity_error;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{RationalInputLimbs, algebraic_pair::AlgebraicCoordinateFormula, check_rational_input};
use cosmos_numeric::{
    NaturalCapacity, RadicalExpression, RadicalWorkspace, RationalRef, integer_from_parts, natural_from_canonical_limbs,
};

pub(super) fn value(
    w: &mut RadicalWorkspace<'_, '_, '_>, value: ValueRef<'_>, masks: [usize; 2],
    check: &mut [u32], width: usize, cancel: CancellationToken<'_>,
) -> Result<AlgebraicCoordinateFormula> {
    let count = 1 << value.root_count();
    let mut rows = [0; 4];
    for (part, out) in rows.iter_mut().enumerate() {
        let zero = cosmos_numeric::field_integer(cosmos_numeric::IntegerSign::Zero, &[], cancel)?;
        let mut terms: [_; 4] = core::array::from_fn(|_| None);
        for (mask, term) in terms.iter_mut().take(count).enumerate() {
            *term = Some(rational(value.coefficient(part, mask)?, check, width, cancel)?);
        }
        let mut resolved = terms.each_ref().map(|r| (0, r.as_ref().unwrap_or(&zero)));
        for (local, (mask, _)) in resolved.iter_mut().take(count).enumerate() {
            *mask = (if local & 1 != 0 { masks[0] } else { 0 })
                | (if local & 2 != 0 { masks[1] } else { 0 });
        }
        *out = w.row(&resolved[..count])?;
    }
    let [constant, weight, radicand, denominator] = rows;
    Ok(AlgebraicCoordinateFormula { numerator: RadicalExpression { constant, weight, radicand }, denominator })
}

pub(super) fn rational<'a>(
    n: RationalInputLimbs<'a>, check: &mut [u32], width: usize, cancel: CancellationToken<'_>,
) -> Result<RationalRef<'a, 'a>> {
    if n.denominator == [1] {
        let numerator = natural_from_canonical_limbs(n.numerator, cancel)?;
        let denominator = natural_from_canonical_limbs(n.denominator, cancel)?;
        return RationalRef::from_unit_denominator(integer_from_parts(n.sign, numerator, cancel)?, denominator, cancel);
    }
    let max_bits = (width as u64).checked_mul(32).ok_or_else(capacity_error)?;
    let planner = NaturalCapacity::for_max_bits(max_bits)?;
    check_rational_input(n, check, &planner, &planner, cancel)
}
