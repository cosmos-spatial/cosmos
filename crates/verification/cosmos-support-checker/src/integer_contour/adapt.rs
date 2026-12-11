use super::{DirectedFragment, IntegerContours, borrowed, fragment::input_error};
use crate::error::{observe, overflow, require};
use cosmos_foundation::{CancellationToken, ErrorCode, Result};
use cosmos_intersection::{ContourClosure, ContourInput, PointInput, PrimitiveFragment, RationalCircleInput, RationalLineInput};
use cosmos_numeric::{IntegerSign, QuadraticRef, RationalRef, integer_from_parts, natural_from_canonical_limbs};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::mem::size_of;

type IntegerRow = [IntegerWords; 7];
type RationalRow<'n> = [RationalRef<'n, 'static>; 7];
type PointRow<'a, 'n> = [QuadraticRef<'a, 'n, 'static>; 4];
const UNIT_DENOMINATOR: &[u32; 1] = &[1];

#[derive(Clone, Copy)]
struct IntegerWords {
    limbs: [u32; 2],
    sign: IntegerSign,
}

/// @brief 同次账目内，将整纳米片段转接为有理载体和端点的精确轮廓。
/// @pre `count` 来自同批 `measure_integer_contours`。借用及固定控制已入账。
/// @post 保持原片段顺序、方向及开闭声明。闭合轮廓核对尾首连接，开放尾首无需相异。
/// @complexity N 个片段和 C 条轮廓需 O(N+C) 时间及 O(N+C) 临时槽。
/// @thread_safety 调用独占暂存，消费函数退出后归还，之后由消费者完成提交或封账。
pub fn with_integer_contours<T>(
    input: IntegerContours<'_>,
    count: usize,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    consume: impl FnOnce(&[ContourInput<'_, '_, 'static>], [u64; 2]) -> Result<T>,
) -> Result<T> {
    observe(cancel)?;
    let mut words = BudgetedScratch::<IntegerRow>::try_allocate(ledger, count)?;
    let widths = encode(input, &mut words, cancel)?;
    require(words.as_slice().len() == count)?;
    let mut rationals = BudgetedScratch::<RationalRow<'_>>::try_allocate(ledger, count)?;
    for row in words.as_slice() {
        observe(cancel)?;
        let [a, b, c, x, y, u, v] = row.each_ref().map(|value| value.rational(cancel));
        rationals.push([a?, b?, c?, x?, y?, u?, v?])?;
    }
    let mut points = BudgetedScratch::<PointRow<'_, '_>>::try_allocate(ledger, count)?;
    for [_, _, _, x, y, u, v] in rationals.as_slice() {
        observe(cancel)?;
        points.push([x, y, u, v].map(QuadraticRef::rational))?;
    }
    let mut fragments = BudgetedScratch::try_allocate(ledger, count)?;
    for ((piece, [a, b, c, ..]), [x, y, u, v]) in input.iter().flat_map(|row| row.fragments)
        .zip(rationals.as_slice()).zip(points.as_slice())
    {
        observe(cancel)?;
        let endpoints = [PointInput { x, y }, PointInput { x: u, y: v }];
        fragments.push(match piece {
            DirectedFragment::Segment { .. } => PrimitiveFragment::Segment {
                line: RationalLineInput { a, b, c }, endpoints,
            },
            DirectedFragment::Arc { direction, .. } => PrimitiveFragment::Arc {
                circle: RationalCircleInput { h: a, k: b, radius_squared: c },
                endpoints, direction: *direction,
            },
        })?;
    }
    let mut contours = BudgetedScratch::try_allocate(ledger, input.len())?;
    let mut remaining = fragments.as_slice();
    for contour in input.iter() {
        observe(cancel)?;
        let (selected, rest) = remaining.split_at_checked(contour.fragments.len()).ok_or_else(overflow)?;
        contours.push(ContourInput { fragments: selected, closure: contour.closure })?;
        remaining = rest;
    }
    consume(contours.as_slice(), widths)
}

fn encode(
    input: IntegerContours<'_>,
    words: &mut BudgetedScratch<'_, IntegerRow>,
    cancel: CancellationToken<'_>,
) -> Result<[u64; 2]> {
    let mut widths = [1, 1];
    for contour in input.iter() {
        observe(cancel)?;
        let pieces = contour.fragments;
        let first = pieces.first().ok_or_else(|| input_error(ErrorCode::ContractMismatch))?;
        let mut previous = first.endpoints()[0];
        for &piece in pieces {
            observe(cancel)?;
            let [start, end] = piece.endpoints();
            let coefficients = piece.exact_coefficients()?;
            if previous != start {
                return Err(input_error(ErrorCode::ContractMismatch));
            }
            previous = end;
            for (index, &coefficient) in coefficients.iter().enumerate() {
                let bits = u64::from(u64::BITS - coefficient.unsigned_abs().leading_zeros());
                let role = usize::from(index >= 3);
                widths[role] = widths[role].max(bits);
            }
            words.push(coefficients.map(IntegerWords::new))?;
        }
        if contour.closure == ContourClosure::Closed && previous != first.endpoints()[0] {
            return Err(input_error(ErrorCode::ContractMismatch));
        }
    }
    Ok(widths)
}

impl IntegerWords {
    fn new(value: i64) -> Self {
        let sign = match value.cmp(&0) {
            core::cmp::Ordering::Less => IntegerSign::Negative,
            core::cmp::Ordering::Equal => IntegerSign::Zero,
            core::cmp::Ordering::Greater => IntegerSign::Positive,
        };
        let magnitude = value.unsigned_abs();
        Self { limbs: [magnitude as u32, (magnitude >> 32) as u32], sign }
    }

    fn rational(&self, cancel: CancellationToken<'_>) -> Result<RationalRef<'_, 'static>> {
        let len = if self.limbs[1] != 0 { 2 } else { usize::from(self.limbs[0] != 0) };
        let numerator = integer_from_parts(self.sign, natural_from_canonical_limbs(&self.limbs[..len], cancel)?, cancel)?;
        let denominator = natural_from_canonical_limbs(UNIT_DENOMINATOR, cancel)?;
        RationalRef::from_unit_denominator(numerator, denominator, cancel)
    }
}

/// 共用整纳米转接及前置借用扫描的固定控制。消费阶段的控制、借用及暂存另计。
pub fn integer_contour_control_bytes() -> u64 {
    fn owner<T>() -> usize {
        size_of::<(BudgetedScratch<'_, T>, Result<BudgetedScratch<'_, T>>)>()
    }
    let owners = owner::<IntegerRow>() + owner::<RationalRow<'_>>() + owner::<PointRow<'_, '_>>()
        + owner::<PrimitiveFragment<'_, '_, '_>>() + owner::<ContourInput<'_, '_, '_>>();
    let control = size_of::<(
        [&ResourceLedger; 3], [ResourceLedger; 2], [CancellationToken<'_>; 6],
        [IntegerContours<'_>; 5], [super::DirectedContour<'_>; 3], [&[DirectedFragment]; 4], [DirectedFragment; 3],
        [IntegerRow; 2], [i64; 7], [Result<RationalRef<'_, '_>>; 7], RationalRow<'_>, PointRow<'_, '_>,
        [PrimitiveFragment<'_, '_, '_>; 2], [ContourInput<'_, '_, '_>; 2],
        [&[PrimitiveFragment<'_, '_, '_>]; 4], [usize; 8], [u64; 6],
        [Result<()>; 3], [core::ops::Range<usize>; 3],
    )>();
    // 各转接数值共同借用同一只读分母幅值，只计一个字。
    (owners + control + size_of::<[u32; 1]>()) as u64 + borrowed::scan_control_bytes()
}
