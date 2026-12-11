use core::cmp::Ordering;

use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    IntegerSign, QuadraticRef, QuadraticWorkspace, RadicalRef, RationalRef, RationalSlot, RationalWorkspace,
    compare_bound_radical, div_rational, integer_from_parts, mul_rational, natural_from_canonical_limbs,
    natural_gcd_capacity, rational_arithmetic_capacity, sub_rational,
};

use super::{GridLocationCapacity, ManufacturingGrid, capacity::overflow};

type Binary = for<'n, 'd> fn(&RationalRef<'_, '_>, &RationalRef<'_, '_>, &'n mut [u32], &'d mut [u32],
    RationalWorkspace<'_>, &cosmos_numeric::RationalOperationCapacity, CancellationToken<'_>) -> Result<RationalRef<'n, 'd>>;

pub(super) fn relative<'o>(
    point: &QuadraticRef<'_, '_, '_>, grid: &ManufacturingGrid<'_, '_, '_>, [center, root]: [RationalSlot<'o>; 2],
    workspace: &mut [u32], capacity: &GridLocationCapacity, cancel: CancellationToken<'_>,
) -> Result<(RationalRef<'o, 'o>, Option<RationalRef<'o, 'o>>)> {
    let QuadraticWorkspace { comparisons: [first, second, ..], mut arithmetic } = QuadraticWorkspace::from_buffer(workspace, &capacity.compare)?;
    let offset = apply(sub_rational, point.center(), grid.origin, first, &mut arithmetic, cancel)?;
    let center = apply(div_rational, &offset, grid.spacing, center, &mut arithmetic, cancel)?;
    let radical = match point.radicand() {
        None => None,
        Some(b) => {
            let square = apply(mul_rational, grid.spacing, grid.spacing, second, &mut arithmetic, cancel)?;
            Some(apply(div_rational, b, &square, root, &mut arithmetic, cancel)?)
        }
    };
    Ok((center, radical))
}

fn apply<'o>(op: Binary, a: &RationalRef<'_, '_>, b: &RationalRef<'_, '_>, output: RationalSlot<'o>,
    workspace: &mut RationalWorkspace<'_>, cancel: CancellationToken<'_>) -> Result<RationalRef<'o, 'o>> {
    let permit = rational_arithmetic_capacity(a, b)?;
    op(a, b, output.numerator, output.denominator, workspace.reborrow(), &permit, cancel)
}

/// 比较已经规范到格号单位的查询值与整数格号，或该编号和下一格之间的半格。
pub(super) fn compare_index(
    value: RadicalRef<'_, '_, '_>, index: i64, half: bool, workspace: &mut [u32],
    capacity: &GridLocationCapacity, cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    // 半格编码 2i+1。完整 i64 域内其幅值不超过 u64::MAX，且分子必为奇数。
    let raw = if half { 2 * i128::from(index) + 1 } else { i128::from(index) };
    let magnitude = u64::try_from(raw.unsigned_abs()).map_err(|_| overflow())?;
    let words = [magnitude as u32, (magnitude >> 32) as u32];
    let used = if words[1] != 0 { 2 } else { usize::from(words[0] != 0) };
    let sign = if raw < 0 { IntegerSign::Negative } else if raw == 0 { IntegerSign::Zero } else { IntegerSign::Positive };
    let n = integer_from_parts(sign, natural_from_canonical_limbs(&words[..used], cancel)?, cancel)?;
    let d = natural_from_canonical_limbs(if half { &[2] } else { &[1] }, cancel)?;
    let bound = if half {
        let (g, s) = natural_gcd_capacity(n.magnitude(), &d)?;
        let QuadraticWorkspace { arithmetic: RationalWorkspace { r4, r5, r6, r7, .. }, .. } = QuadraticWorkspace::from_buffer(workspace, &capacity.compare)?;
        RationalRef::check_reduced_parts(n, d, [r4, r5, r6, r7], &g, &s, cancel)?
    } else {
        RationalRef::from_unit_denominator(n, d, cancel)?
    };
    let bound = QuadraticRef::rational(&bound);
    compare_bound_radical(value, (&bound).into(), QuadraticWorkspace::from_buffer(workspace, &capacity.compare)?, &capacity.compare, cancel)
}
