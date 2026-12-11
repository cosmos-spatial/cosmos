//! 构造链逐步取得真实位许可；复制及常量沿既有规范入口。
use crate::storage::reborrow;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    IntegerSign, RationalOperationCapacity, RationalRef, RationalSlot, RationalWorkspace, integer_from_parts,
    natural_from_canonical_limbs, normalize_rational, rational_arithmetic_capacity, rational_normalization_capacity,
    rational_sqrt_capacity, sqrt_rational,
};

pub(crate) type Binary = for<'n, 'd> fn(
    &RationalRef<'_, '_>,
    &RationalRef<'_, '_>,
    &'n mut [u32],
    &'d mut [u32],
    RationalWorkspace<'_>,
    &RationalOperationCapacity,
    CancellationToken<'_>,
) -> Result<RationalRef<'n, 'd>>;

pub(crate) fn put<'o>(
    operation: Binary,
    left: &RationalRef<'_, '_>,
    right: &RationalRef<'_, '_>,
    output: RationalSlot<'o>,
    work: &mut RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'o, 'o>> {
    let capacity = rational_arithmetic_capacity(left, right)?;
    operation(left, right, output.numerator, output.denominator, reborrow(work), &capacity, cancel)
}

pub(crate) fn calculate<'s>(
    operation: Binary,
    left: &RationalRef<'_, '_>,
    right: &RationalRef<'_, '_>,
    output: &'s mut RationalSlot<'_>,
    work: &mut RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'s, 's>> {
    put(
        operation,
        left,
        right,
        RationalSlot {
            numerator: &mut *output.numerator,
            denominator: &mut *output.denominator,
        },
        work,
        cancel,
    )
}

pub(crate) fn root<'s>(
    input: &RationalRef<'_, '_>,
    output: &'s mut RationalSlot<'_>,
    work: &mut RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<Option<RationalRef<'s, 's>>> {
    let capacity = rational_sqrt_capacity(input)?;
    sqrt_rational(input, &mut *output.numerator, &mut *output.denominator, reborrow(work), &capacity, cancel)
}

/// 规范化单字非负常量；局部单字输出不在幅值缓冲布局内，须随控制数据计量。
pub(crate) fn constant<'s>(
    value: u32,
    output: RationalSlot<'s>,
    work: &mut RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'s, 's>> {
    let word = [value];
    let sign = if value == 0 {
        IntegerSign::Zero
    } else {
        IntegerSign::Positive
    };
    let magnitude = natural_from_canonical_limbs(if value == 0 { &[] } else { &word }, cancel)?;
    let numerator = integer_from_parts(sign, magnitude, cancel)?;
    let denominator = integer_from_parts(IntegerSign::Positive, natural_from_canonical_limbs(&[1], cancel)?, cancel)?;
    let (n, d, g, s) = rational_normalization_capacity(&numerator, &denominator)?;
    normalize_rational(
        &numerator,
        &denominator,
        output.numerator,
        output.denominator,
        &mut *work.r4,
        &mut *work.r5,
        &mut *work.r6,
        &mut *work.r7,
        &n,
        &d,
        &g,
        &s,
        cancel,
    )
}
