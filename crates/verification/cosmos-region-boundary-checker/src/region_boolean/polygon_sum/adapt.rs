use super::{Vertex, blocks::cross};
use crate::error::{cancel_at, capacity_error, observe, rejected, require};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_intersection::{
    ContourClosure, ContourInput, PointInput, PrimitiveFragment, RationalLineInput,
};
use cosmos_numeric::{
    IntegerSign, QuadraticRef, RationalRef, integer_from_parts, natural_from_canonical_limbs,
};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::mem::size_of;

const ONE: &[u32] = &[1];

#[derive(Clone, Copy)]
struct Integral {
    sign: IntegerSign,
    magnitude: [u32; 2],
}

impl Integral {
    fn new(value: i64) -> Self {
        let sign = if value > 0 {
            IntegerSign::Positive
        } else if value < 0 {
            IntegerSign::Negative
        } else {
            IntegerSign::Zero
        };
        let n = value.unsigned_abs();
        Self {
            sign,
            magnitude: [n as u32, (n >> 32) as u32],
        }
    }

    fn rational(&self, cancel: CancellationToken<'_>) -> Result<RationalRef<'_, 'static>> {
        let n = if self.magnitude[1] != 0 {
            2
        } else {
            usize::from(self.magnitude[0] != 0)
        };
        let numerator = integer_from_parts(
            self.sign,
            natural_from_canonical_limbs(&self.magnitude[..n], cancel)?,
            cancel,
        )?;
        RationalRef::from_unit_denominator(
            numerator,
            natural_from_canonical_limbs(ONE, cancel)?,
            cancel,
        )
    }
}

/// @brief 将生成整点闭环桥接至旧域精确有理线段，允许生成坐标每轴 ±2·10⁹ nm。
/// @note 由实际端点直接构造 c=xv−yu。每项至多 4·10¹⁸，i128 计算后受检收窄至 i64。
/// @complexity O(N+C) 动态储量和操作，N 为边数、C 为轮廓数。消费后全部归还。
pub(super) fn with_lines<T>(
    vertices: &[Vertex],
    ends: &[usize],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    consume: impl FnOnce(&[ContourInput<'_, '_, 'static>], [u64; 2]) -> Result<T>,
) -> Result<T> {
    let mut encoded = BudgetedScratch::try_allocate(ledger, vertices.len())?;
    let mut widths = [1, 1];
    let mut start = 0;
    for &end in ends {
        observe(cancel)?;
        let ring = vertices.get(start..end).ok_or_else(capacity_error)?;
        require(ring.len() >= 3)?;
        for (j, &a) in ring.iter().enumerate() {
            observe(cancel)?;
            let b = ring[(j + 1) % ring.len()];
            require(a != b && a.iter().all(|x| x.unsigned_abs() <= 2_000_000_000))?;
            let [x, y] = a;
            let [u, v] = b;
            let row = [
                y - v,
                u - x,
                i64::try_from(cross(a, b)).map_err(|_| capacity_error())?,
                x,
                y,
                u,
                v,
            ];
            for (i, &value) in row.iter().enumerate() {
                let width = &mut widths[usize::from(i >= 3)];
                *width = (*width).max(u64::from(u64::BITS - value.unsigned_abs().leading_zeros()));
            }
            encoded.push(row.map(Integral::new))?;
        }
        start = end;
    }
    require(start == vertices.len())?;
    let mut rationals = BudgetedScratch::try_allocate(ledger, vertices.len())?;
    for row in encoded.as_slice() {
        observe(cancel)?;
        let [a, b, c, x, y, u, v] = row.each_ref().map(|term| term.rational(cancel));
        rationals.push([a?, b?, c?, x?, y?, u?, v?])?;
    }
    let mut bindings = BudgetedScratch::try_allocate(ledger, vertices.len())?;
    for [a, b, c, x, y, u, v] in rationals.as_slice() {
        observe(cancel)?;
        bindings.push((
            RationalLineInput { a, b, c },
            [x, y, u, v].map(QuadraticRef::rational),
        ))?;
    }
    let mut fragments = BudgetedScratch::try_allocate(ledger, vertices.len())?;
    for (line, [x, y, u, v]) in bindings.as_slice() {
        observe(cancel)?;
        fragments.push(PrimitiveFragment::Segment {
            line: *line,
            endpoints: [PointInput { x, y }, PointInput { x: u, y: v }],
        })?;
    }
    let mut contours = BudgetedScratch::try_allocate(ledger, ends.len())?;
    let mut start = 0;
    for &end in ends {
        observe(cancel)?;
        contours.push(ContourInput {
            fragments: &fragments.as_slice()[start..end],
            closure: ContourClosure::Closed,
        })?;
        start = end;
    }
    bind_lines(vertices, ends, contours.as_slice(), cancel)
        .map_err(cancel_at(ErrorStage::CandidateValidation))?;
    consume(contours.as_slice(), widths)
}

/// @brief 把实际交给排列的数值视图绑定回原已核整点层，每片段独立核两端和载线。
/// @note 用端点方程核实际直线，保留同一方向与隐式闭合，不以编码行或其位宽代替几何。
fn bind_lines(
    vertices: &[Vertex],
    ends: &[usize],
    contours: &[ContourInput<'_, '_, '_>],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    require(contours.len() == ends.len())?;
    let mut start = 0;
    for (&end, contour) in ends.iter().zip(contours) {
        observe(cancel)?;
        let ring = vertices.get(start..end).ok_or_else(rejected)?;
        require(
            contour.fragments.len() == ring.len() && contour.closure == ContourClosure::Closed,
        )?;
        for (i, fragment) in contour.fragments.iter().enumerate() {
            observe(cancel)?;
            let PrimitiveFragment::Segment { line, endpoints } = fragment else {
                return Err(rejected());
            };
            let expected = [ring[i], ring[(i + 1) % ring.len()]];
            for (point, position) in endpoints.iter().zip(expected) {
                require(point.x.radicand().is_none() && point.y.radicand().is_none())?;
                require(
                    [integer(point.x.center())?, integer(point.y.center())?]
                        == position.map(i128::from),
                )?;
            }
            let [a, b, c] = [line.a, line.b, line.c].map(integer);
            let [a, b, c] = [a?, b?, c?];
            require(
                (a != 0 || b != 0)
                    && expected
                        .into_iter()
                        .all(|[x, y]| a * i128::from(x) + b * i128::from(y) + c == 0),
            )?;
        }
        start = end;
    }
    require(start == vertices.len())
}

fn integer(q: &RationalRef<'_, '_>) -> Result<i128> {
    require(q.denominator().limbs() == [1])?;
    let numerator = q.numerator();
    let words = numerator.magnitude().limbs();
    require(words.len() <= 2)?;
    let n = words
        .iter()
        .rev()
        .fold(0i128, |m, &limb| (m << 32) + i128::from(limb));
    Ok(if matches!(numerator.sign(), IntegerSign::Negative) {
        -n
    } else {
        n
    })
}

pub(super) fn control_bytes() -> u64 {
    size_of::<(
        [BudgetedScratch<'_, Integral>; 14],
        [[Integral; 7]; 3],
        [RationalRef<'_, '_>; 18],
        [QuadraticRef<'_, '_, '_>; 12],
        [PrimitiveFragment<'_, '_, '_>; 4],
        [ContourInput<'_, '_, '_>; 6],
        [Result<RationalRef<'_, '_>>; 10],
        [i64; 30],
        [i128; 16],
        [usize; 22],
        [CancellationToken<'_>; 9],
    )>() as u64
}
