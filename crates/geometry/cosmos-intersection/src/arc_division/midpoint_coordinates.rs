//! 解析中点的规范点回写、对拓选择与受检视图。

use super::short;
use crate::{ExactCoordinate, ExactPoint};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{FieldArithmetic, QuadraticBranch, QuadraticRef, RationalRef, RationalSlot};

pub(super) fn reverse_branch(branch: QuadraticBranch) -> QuadraticBranch {
    match branch {
        QuadraticBranch::Positive => QuadraticBranch::Negative,
        QuadraticBranch::Negative => QuadraticBranch::Positive,
    }
}

pub(super) fn shift<'o>(
    point: &ExactPoint<'_>,
    center: [&RationalRef<'_, '_>; 2],
    flip: bool,
    [x, y]: [[RationalSlot<'o>; 2]; 2],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<ExactPoint<'o>> {
    fn axis<'o>(
        value: &ExactCoordinate<'_>,
        center: &RationalRef<'_, '_>,
        flip: bool,
        [c, r]: [RationalSlot<'o>; 2],
        ops: &mut FieldArithmetic<'_, '_, '_>,
    ) -> Result<ExactCoordinate<'o>> {
        let (v, b) = value.components();
        let center = if flip {
            ops.sub(center, v, c)?
        } else {
            ops.add(center, v, c)?
        };
        let radical = b
            .map(|(branch, d)| -> Result<_> {
                let branch = if flip { reverse_branch(branch) } else { branch };
                Ok((branch, d.copy_to(r, ops.cancel)?))
            })
            .transpose()?;
        Ok(ExactCoordinate { center, radical })
    }
    Ok(ExactPoint {
        x: axis(point.x(), center[0], flip, x, ops)?,
        y: axis(point.y(), center[1], flip, y, ops)?,
    })
}

pub(super) fn view<'s, 'o>(
    value: &'s ExactCoordinate<'o>,
    [a, b, c]: &mut [RationalSlot<'_>; 3],
    cancel: CancellationToken<'_>,
) -> Result<QuadraticRef<'s, 'o, 'o>> {
    if let Some((root, remainder, threshold)) = value.view_capacity()?
        && (a.numerator.len() < root.limb_capacity()
            || b.numerator.len() < remainder.limb_capacity()
            || c.numerator.len() < threshold.limb_capacity())
    {
        return Err(short());
    }
    value.quadratic_view(a.numerator, b.numerator, c.numerator, cancel)
}
