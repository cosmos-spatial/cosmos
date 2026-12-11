use super::storage::arithmetic;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    IntegerSign, NaturalRef, RationalRef, RationalSlot, RationalWorkspace, integer_from_parts,
    natural_from_canonical_limbs, normalize_rational, rational_normalization_capacity,
};

pub(super) struct Scratch<'w, 'c> {
    pub(super) values: &'w mut [u32],
    pub(super) naturals: &'w mut [u32],
    pub(super) operations: RationalWorkspace<'w>,
    pub(super) words: usize,
    pub(super) cancel: CancellationToken<'c>,
}

impl<'w, 'c> Scratch<'w, 'c> {
    pub(super) fn new(buffer: &'w mut [u32], words: usize, cancel: CancellationToken<'c>) -> Self {
        let (values, tail) = buffer.split_at_mut(2 * super::capacity::WORK_RATIONALS * words);
        let (naturals, operations) = tail.split_at_mut(8 * words);
        Self {
            values,
            naturals,
            operations: arithmetic(operations, words),
            words,
            cancel,
        }
    }
}

pub(super) fn ratio<'s>(
    numerator: NaturalRef<'_>,
    sign: IntegerSign,
    denominator: &NaturalRef<'_>,
    output: RationalSlot<'s>,
    operations: &mut RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'s, 's>> {
    let n = integer_from_parts(sign, numerator, cancel)?;
    let d = integer_from_parts(
        IntegerSign::Positive,
        natural_from_canonical_limbs(denominator.limbs(), cancel)?,
        cancel,
    )?;
    let (nc, dc, gc, sc) = rational_normalization_capacity(&n, &d)?;
    normalize_rational(
        &n,
        &d,
        output.numerator,
        output.denominator,
        operations.r4,
        operations.r5,
        operations.r6,
        operations.r7,
        &nc,
        &dc,
        &gc,
        &sc,
        cancel,
    )
}

pub(super) fn copy<'s>(
    value: &RationalRef<'_, '_>,
    negate: bool,
    output: RationalSlot<'s>,
    operations: &mut RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'s, 's>> {
    let sign = match (value.numerator().sign(), negate) {
        (IntegerSign::Positive, true) => IntegerSign::Negative,
        (IntegerSign::Negative, true) => IntegerSign::Positive,
        (sign, _) => sign,
    };
    let magnitude = natural_from_canonical_limbs(value.numerator().magnitude().limbs(), cancel)?;
    ratio(
        magnitude,
        sign,
        value.denominator(),
        output,
        operations,
        cancel,
    )
}

pub(super) fn integer<'s>(
    value: u64,
    output: RationalSlot<'s>,
    operations: &mut RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'s, 's>> {
    let limbs = [value as u32, (value >> 32) as u32];
    let n = if value == 0 {
        0
    } else if limbs[1] == 0 {
        1
    } else {
        2
    };
    let sign = if value == 0 {
        IntegerSign::Zero
    } else {
        IntegerSign::Positive
    };
    ratio(
        natural_from_canonical_limbs(&limbs[..n], cancel)?,
        sign,
        &natural_from_canonical_limbs(&[1], cancel)?,
        output,
        operations,
        cancel,
    )
}
