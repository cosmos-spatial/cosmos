use super::{Buffer, Numbers};
use crate::error::capacity_error;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::{IntegerSign, RationalRef};

impl Numbers<'_> {
    pub(super) fn rational(&mut self, r: &RationalRef<'_, '_>, cancel: CancellationToken<'_>) -> Result<()> {
        append_rational(&mut self.words, RationalInputLimbs {
            sign: r.numerator().sign(),
            numerator: r.numerator().magnitude().limbs(),
            denominator: r.denominator().limbs(),
        }, cancel)
    }
}

pub(super) fn append_rational(
    out: &mut Buffer<'_, u32>, r: RationalInputLimbs<'_>, cancel: CancellationToken<'_>,
) -> Result<()> {
    let sign = match r.sign { IntegerSign::Zero => 0, IntegerSign::Positive => 1, IntegerSign::Negative => 2 };
    let n = u32::try_from(r.numerator.len()).map_err(|_| capacity_error())?;
    let d = u32::try_from(r.denominator.len()).map_err(|_| capacity_error())?;
    out.extend(&[sign, n, d], cancel)?;
    out.extend(r.numerator, cancel)?;
    out.extend(r.denominator, cancel)
}
