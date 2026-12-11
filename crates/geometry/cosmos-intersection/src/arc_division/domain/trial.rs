//! 只在两轴根共享域时形成可交给 AJ 的绝对候选点。

use super::super::{invariant, midpoint_coordinates::view};
use crate::{ExactCoordinate, ExactPoint, RationalCircleInput};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{FieldArithmetic, QuadraticRef, RationalSlot, RationalWorkspace, same_rational};
use cosmos_polynomial::RootCandidate;

/// 正常的两轴异域组返回 None，错误始终传播。
pub(super) fn candidate<'s>(
    x: &RootCandidate<'_>,
    y: &RootCandidate<'_>,
    circle: RationalCircleInput<'_, '_, '_>,
    slots: &'s mut [RationalSlot<'_>; 6],
    arithmetic: &mut RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<Option<ExactPoint<'s>>> {
    let [px, rx, py, ry, rebase, ratio] = slots;
    let mut ops = FieldArithmetic {
        workspace: arithmetic,
        cancel,
    };
    if let (Some(d), Some(e)) = (&x.radicand, &y.radicand)
        && !same_rational(d, e, cancel)?
        && ops
            .rebase(d, e, rebase.reborrow(), ratio.reborrow())?
            .is_none()
    {
        return Ok(None);
    }
    let mut shift = |root: &RootCandidate<'_>, origin, c, r| {
        let center = ops.add(origin, &root.center, c)?;
        let radical = match (&root.radicand, root.branch) {
            (None, None) => None,
            (Some(radicand), Some(branch)) => Some((branch, radicand.copy_to(r, cancel)?)),
            _ => return Err(invariant()),
        };
        Ok(ExactCoordinate { center, radical })
    };
    Ok(Some(ExactPoint {
        x: shift(x, circle.h, px.reborrow(), rx.reborrow())?,
        y: shift(y, circle.k, py.reborrow(), ry.reborrow())?,
    }))
}

/// 试点数值只借候选的四个输出槽，资格检查可复用此时空闲的三个自然数槽。
pub(super) fn view_trial<'p, 'o>(
    point: &'p ExactPoint<'o>,
    arithmetic: &mut RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<[QuadraticRef<'p, 'o, 'o>; 2]> {
    let mut scratch = [
        &mut *arithmetic.r0,
        &mut *arithmetic.r1,
        &mut *arithmetic.r2,
    ]
    .map(|n| RationalSlot {
        numerator: n,
        denominator: &mut [],
    });
    Ok([
        view(point.x(), &mut scratch, cancel)?,
        view(point.y(), &mut scratch, cancel)?,
    ])
}
