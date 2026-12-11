use super::{
    capacity::overflow,
    geometry::{Scalar, coordinate},
    rational_work::{Scratch, ratio},
};
use crate::{
    ArrangementComponents,
    rational_steps::put,
    storage::{chunks, slots},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    IntegerSign, NaturalRef, QuadraticBranch, RationalRef, RationalSlot, RationalWorkspace,
    add_natural, add_rational, compare_natural, div_rem_natural, natural_add_capacity,
    natural_div_rem_capacity, natural_from_canonical_limbs, natural_shl_capacity,
    natural_sqrt_rem_capacity, natural_sub_capacity, shl_natural, sqrt_rem_natural, sub_natural,
};
use core::cmp::Ordering;

pub(super) struct Rectangle<'o> {
    pub(super) x: [RationalRef<'o, 'o>; 2],
    pub(super) y: [RationalRef<'o, 'o>; 2],
    pub(super) west: RationalRef<'o, 'o>,
}

/// @brief 由真实最左点取严格闭外包和内部西向横坐标。
/// @pre 矩形输出五槽独占；精度由本次探测容量许可覆盖。
/// @post P 严格位于矩形内部，west 严格位于左边界与 P.x 之间。
/// 取 h=2^(-n)，精确整数根给出宽 h 的真开区间，四周各补 h，
/// 西向横坐标为基础区间下端减 h/2。根窗只用于见证。
pub(super) fn rectangle<'o>(
    skeleton: &ArrangementComponents<'_, '_, '_, '_>,
    vertex: usize,
    precision: u64,
    output: [RationalSlot<'o>; 5],
    scratch: &mut Scratch<'_, '_>,
) -> Result<Rectangle<'o>> {
    let [left, right, bottom, top, west] = output;
    let (x, west) = axis(
        coordinate(skeleton, vertex, 0)?,
        precision,
        [left, right],
        Some(west),
        scratch,
    )?;
    let (y, _) = axis(
        coordinate(skeleton, vertex, 1)?,
        precision,
        [bottom, top],
        None,
        scratch,
    )?;
    Ok(Rectangle {
        x,
        y,
        west: west.ok_or_else(crate::overlap_preflight::invalid)?,
    })
}

fn axis<'o>(
    coord: Scalar<'_>,
    n: u64,
    [lo, hi]: [RationalSlot<'o>; 2],
    west: Option<RationalSlot<'o>>,
    scratch: &mut Scratch<'_, '_>,
) -> Result<([RationalRef<'o, 'o>; 2], Option<RationalRef<'o, 'o>>)> {
    let cancel = scratch.cancel;
    let [
        shifted,
        quotient,
        div_rem,
        root,
        root_rem,
        threshold,
        doubled,
        denominator,
    ] = chunks::<8>(scratch.naturals, scratch.words);
    let one = natural_from_canonical_limbs(&[1], cancel)?;
    let shift = n.checked_add(1).ok_or_else(overflow)?;
    let denominator = shl_natural(
        &one,
        shift,
        denominator,
        &natural_shl_capacity(&one, shift)?,
        cancel,
    )?;
    let (base, branch, offsets) = match coord.root {
        None => (
            natural_from_canonical_limbs(&[], cancel)?,
            QuadraticBranch::Positive,
            [-3, 3, -2],
        ),
        Some((branch, b)) => {
            let n2 = n.checked_mul(2).ok_or_else(overflow)?;
            let src = b.numerator().magnitude();
            let scaled = shl_natural(src, n2, shifted, &natural_shl_capacity(src, n2)?, cancel)?;
            let (qc, rc) = natural_div_rem_capacity(&scaled, b.denominator())?;
            let (q, _) = div_rem_natural(
                &scaled,
                b.denominator(),
                quotient,
                div_rem,
                &qc,
                &rc,
                cancel,
            )?;
            let (sc, rc, tc) = natural_sqrt_rem_capacity(&q)?;
            let (floor, _) =
                sqrt_rem_natural(&q, root, root_rem, threshold, &sc, &rc, &tc, cancel)?;
            let base = shl_natural(
                &floor,
                1,
                doubled,
                &natural_shl_capacity(&floor, 1)?,
                cancel,
            )?;
            let offsets = match branch {
                QuadraticBranch::Positive => [-2, 4, -1],
                QuadraticBranch::Negative => [4, -2, 3],
            };
            (base, branch, offsets)
        }
    };
    let [low, high] = [lo, hi];
    let mut adjust = |addition, output| {
        let [offset] = slots::<1>(scratch.values, scratch.words);
        let mut dyadic = Dyadic {
            base: &base,
            denominator: &denominator,
            branch,
            scratch: &mut *div_rem,
            cancel,
        };
        let term = dyadic.offset(addition, offset, &mut scratch.operations)?;
        put(
            add_rational,
            coord.center,
            &term,
            output,
            &mut scratch.operations,
            cancel,
        )
    };
    let lo = adjust(offsets[0], low)?;
    let hi = adjust(offsets[1], high)?;
    let west = west.map(|out| adjust(offsets[2], out)).transpose()?;
    Ok(([lo, hi], west))
}

/// 以共同分母 2^(n+1) 改写有裕量边界，避免两次有理加法虚增中间分母。
struct Dyadic<'s, 'c> {
    base: &'s NaturalRef<'s>,
    denominator: &'s NaturalRef<'s>,
    branch: QuadraticBranch,
    scratch: &'s mut [u32],
    cancel: CancellationToken<'c>,
}

impl Dyadic<'_, '_> {
    fn offset<'o>(
        &mut self,
        delta: i32,
        output: RationalSlot<'o>,
        operations: &mut RationalWorkspace<'_>,
    ) -> Result<RationalRef<'o, 'o>> {
        let small = [delta.unsigned_abs()];
        let unit = natural_from_canonical_limbs(&small, self.cancel)?;
        let (magnitude, negative) = if delta > 0 {
            (
                add_natural(
                    self.base,
                    &unit,
                    self.scratch,
                    &natural_add_capacity(self.base, &unit)?,
                    self.cancel,
                )?,
                false,
            )
        } else {
            let negative = compare_natural(self.base, &unit, self.cancel)? == Ordering::Less;
            let (upper, lower) = if negative {
                (&unit, self.base)
            } else {
                (self.base, &unit)
            };
            (
                sub_natural(
                    upper,
                    lower,
                    self.scratch,
                    &natural_sub_capacity(upper)?,
                    self.cancel,
                )?,
                negative,
            )
        };
        let sign = if magnitude.limbs().is_empty() {
            IntegerSign::Zero
        } else if negative ^ matches!(self.branch, QuadraticBranch::Negative) {
            IntegerSign::Negative
        } else {
            IntegerSign::Positive
        };
        ratio(
            magnitude,
            sign,
            self.denominator,
            output,
            operations,
            self.cancel,
        )
    }
}
