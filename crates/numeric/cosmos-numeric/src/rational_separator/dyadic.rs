use cosmos_foundation::{CancellationToken, Result};

use crate::{
    IntegerSign, NaturalRef, RationalRef, RationalSlot, RationalWorkspace, add_natural, div_rem_natural,
    integer_from_parts, natural_add_capacity, natural_div_rem_capacity, natural_from_canonical_limbs,
    natural_shl_capacity, natural_sqrt_rem_capacity, normalize_rational, rational_normalization_capacity,
    shl_natural, sqrt_rem_natural,
};

use super::capacity::overflow;

pub(super) fn dyadic_offset<'a>(
    radicand: Option<&RationalRef<'_, '_>>, sign: IntegerSign, precision: u64,
    [scaled, quotient, remainder, root, root_rem, threshold]: [&mut [u32]; 6],
    slot: RationalSlot<'a>, work: &mut RationalWorkspace<'_>, cancel: CancellationToken<'_>,
) -> Result<RationalRef<'a, 'a>> {
    let one = natural_from_canonical_limbs(&[1], cancel)?;
    let power_capacity = natural_shl_capacity(&one, precision)?;
    let power = shl_natural(&one, precision, threshold, &power_capacity, cancel)?;
    let (raw, sign) = if let Some(radicand) = radicand {
        let k = scaled_root(radicand, precision, [scaled, quotient, &mut *remainder, root_rem], root, cancel)?;
        match sign {
            IntegerSign::Positive => {
                let capacity = natural_add_capacity(&k, &one)?;
                (add_natural(&k, &one, remainder, &capacity, cancel)?, IntegerSign::Positive)
            }
            IntegerSign::Negative if !k.limbs().is_empty() => (k, IntegerSign::Negative),
            _ => (k, IntegerSign::Zero),
        }
    } else {
        (one, IntegerSign::Positive)
    };
    normalize_parts(raw, power, sign, slot, work, cancel)
}

fn scaled_root<'a>(
    radicand: &RationalRef<'_, '_>, precision: u64,
    [scaled, quotient, div_rem, root_remainder]: [&mut [u32]; 4],
    root: &'a mut [u32],
    cancel: CancellationToken<'_>,
) -> Result<NaturalRef<'a>> {
    let shift = precision.checked_mul(2).ok_or_else(overflow)?;
    let value = radicand.numerator().magnitude();
    let shifted = shl_natural(value, shift, &mut *scaled, &natural_shl_capacity(value, shift)?, cancel)?;
    let denominator = radicand.denominator();
    let (qc, dc) = natural_div_rem_capacity(&shifted, denominator)?;
    let (whole, _) = div_rem_natural(&shifted, denominator, quotient, div_rem, &qc, &dc, cancel)?;
    let (rc, remc, tc) = natural_sqrt_rem_capacity(&whole)?;
    // 移位值已由整数商消费，原移位槽可用于平方根阈。
    let (value, _) = sqrt_rem_natural(&whole, root, root_remainder, scaled, &rc, &remc, &tc, cancel)?;
    Ok(value)
}

pub(super) fn normalize_parts<'a>(
    numerator: NaturalRef<'_>, denominator: NaturalRef<'_>, sign: IntegerSign,
    slot: RationalSlot<'a>, work: &mut RationalWorkspace<'_>, cancel: CancellationToken<'_>,
) -> Result<RationalRef<'a, 'a>> {
    let n = integer_from_parts(sign, numerator, cancel)?;
    let d = integer_from_parts(IntegerSign::Positive, denominator, cancel)?;
    let (nc, dc, gc, sc) = rational_normalization_capacity(&n, &d)?;
    normalize_rational(&n, &d, slot.numerator, slot.denominator,
        &mut *work.r4, &mut *work.r5, &mut *work.r6, &mut *work.r7, &nc, &dc, &gc, &sc, cancel)
}
