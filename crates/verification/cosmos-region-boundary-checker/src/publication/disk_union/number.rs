use super::super::{RegionPoint, encode::Writer, numbers::Record};
use super::geometry::Dyadic;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    ExactPoint, FragmentIntersectionPoint, PointInput, QuadraticInputLimbs, RationalCircleInput,
    RationalInputLimbs, SupportPredicates, check_quadratic_input, check_rational_input,
};
use cosmos_numeric::{IntegerSign, NaturalCapacity, QuadraticBranch, QuadraticComparisonCapacity, QuadraticRef,
    RadicalRef, RationalRef, quadratic_comparison_capacity};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

// v=C₂−C₁，S=|v|²<2⁶³，p=4S+d₁²−d₂²。真根按
// C₁+(pv±Jv√q)/(8S) 给出，q=16S·d₁²−p²<2¹³¹。
// 每轴根内数规范分子小于 2¹⁹³，分母小于 2¹³²。有理中心及完全平方退化
// 的坐标分子小于 2⁹⁹，分母小于 2⁶⁶。约分只减小幅值。
const LIMBS: usize = 7;
const MAX_BITS: u64 = 193;
const POINT_WORDS: usize = 2 + 4 * (3 + 2 * LIMBS);

/// 仅为真穿越保存两个已经构造的规范精确点。同一批中全部单盘仍用定长圆参数。
pub(super) struct WidePoint {
    words: [u32; POINT_WORDS],
    len: usize,
}

impl WidePoint {
    pub(super) fn copy_from(point: &ExactPoint<'_>, cancel: CancellationToken<'_>) -> Result<Self> {
        let mut words = [0; POINT_WORDS];
        let mut writer = Writer::new(Some(&mut words), 0, cancel);
        writer.point(FragmentIntersectionPoint::Constructed(point))?;
        let (_, len) = writer.finish()?;
        Ok(Self { words, len })
    }

    pub(super) fn point(&self) -> Result<RegionPoint<'_>> {
        let mut row = Record::new(&self.words[..self.len]);
        let point = row.point()?;
        row.finish()?;
        Ok(point)
    }

    pub(super) fn write(&self, writer: &mut Writer<'_, '_>) -> Result<()> {
        writer.limbs(&self.words[..self.len])
    }
}

/// 使用同次借用的多字比较区，标量排序可跨不同二次域。
pub(super) struct Numbers<'l, 'c> {
    capacity: QuadraticComparisonCapacity,
    storage: BudgetedScratch<'l, u32>,
    cancel: CancellationToken<'c>,
}

impl<'l, 'c> Numbers<'l, 'c> {
    pub(super) fn new(ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Result<Self> {
        let capacity = quadratic_comparison_capacity(MAX_BITS)?;
        let storage = BudgetedScratch::try_allocate_filled(ledger, capacity.amplitude_layout().capacity(), 0, cancel)?;
        Ok(Self { capacity, storage, cancel })
    }

    pub(super) fn order(&mut self, a: [QuadraticInputLimbs<'_>; 2], b: [QuadraticInputLimbs<'_>; 2]) -> Result<Ordering> {
        for (a, b) in a.into_iter().zip(b) {
            let order = match (doubled_axis(a), doubled_axis(b)) {
                (Some(a), Some(b)) => a.cmp(&b),
                _ => {
                    let [a, b] = [self.coordinate(a)?, self.coordinate(b)?];
                    let workspace = self.storage.as_mut_slice();
                    let [a, b] = [a.quadratic(workspace, self.cancel)?, b.quadratic(workspace, self.cancel)?];
                    self.predicates()?.scalars(RadicalRef::from(&a), RadicalRef::from(&b))?
                }
            };
            if order != Ordering::Equal { return Ok(order); }
        }
        Ok(Ordering::Equal)
    }

    pub(super) fn coordinates<'p>(&mut self, point: RegionPoint<'p>) -> Result<[Coordinate<'p>; 2]> {
        let [x, y] = point.0.map(QuadraticInputLimbs::from);
        Ok([self.coordinate(x)?, self.coordinate(y)?])
    }

    fn coordinate<'p>(&mut self, input: QuadraticInputLimbs<'p>) -> Result<Coordinate<'p>> {
        let center = self.rational(input.center)?;
        let radical = input.radical.map(|(branch, b)| self.rational(b).map(|b| (branch, b))).transpose()?;
        Ok(Coordinate { center, radical })
    }

    pub(super) fn rational<'p>(&mut self, input: RationalInputLimbs<'p>) -> Result<RationalRef<'p, 'p>> {
        rational(input, self.storage.as_mut_slice(), MAX_BITS, self.cancel)
    }

    pub(super) fn as_point<'a, 'p>(&mut self, [x, y]: &'a [Coordinate<'p>; 2]) -> Result<[QuadraticRef<'a, 'p, 'p>; 2]> {
        let workspace = self.storage.as_mut_slice();
        Ok([x.quadratic(workspace, self.cancel)?, y.quadratic(workspace, self.cancel)?])
    }

    pub(super) fn predicates(&mut self) -> Result<SupportPredicates<'_, '_>> {
        SupportPredicates::new(self.storage.as_mut_slice(), &self.capacity, self.cancel)
    }
}

pub(super) struct Coordinate<'p> {
    center: RationalRef<'p, 'p>,
    radical: Option<(QuadraticBranch, RationalRef<'p, 'p>)>,
}

impl<'p> Coordinate<'p> {
    fn quadratic<'a>(&'a self, workspace: &mut [u32], cancel: CancellationToken<'_>) -> Result<QuadraticRef<'a, 'p, 'p>> {
        check_quadratic_input(&self.center, self.radical.as_ref().map(|(branch, b)| (*branch, b)), workspace, cancel)
    }
}

pub(super) fn point_input<'a, 'p>([x, y]: &'a [QuadraticRef<'a, 'p, 'p>; 2]) -> PointInput<'a, 'p, 'p> {
    PointInput { x, y }
}

pub(super) fn doubled_axis(input: QuadraticInputLimbs<'_>) -> Option<i64> {
    let value = input.center;
    if input.radical.is_some() { return None; }
    let &[denominator @ (1 | 2)] = value.denominator else { return None; };
    let magnitude = match value.numerator {
        [] if matches!(value.sign, IntegerSign::Zero) => 0,
        [low] => u64::from(*low),
        [low, high] => (u64::from(*high) << 32) | u64::from(*low),
        _ => return None,
    };
    let magnitude = i64::try_from(magnitude.checked_mul(2 / u64::from(denominator))?).ok()?;
    Some(if matches!(value.sign, IntegerSign::Negative) { -magnitude } else { magnitude })
}

pub(super) fn write_rat(writer: &mut Writer<'_, '_>, value: RationalInputLimbs<'_>) -> Result<()> {
    writer.raw_rational(value.sign, value.numerator, value.denominator)
}

pub(super) fn read_circle<'a>(
    geometry: &'a [Dyadic; 3], workspace: &mut [u32], cancel: CancellationToken<'_>,
) -> Result<[RationalRef<'a, 'a>; 3]> {
    let [h, k, r] = geometry.each_ref().map(Dyadic::limbs);
    Ok([rational(h, workspace, 64, cancel)?, rational(k, workspace, 64, cancel)?, rational(r, workspace, 64, cancel)?])
}

pub(super) fn circle<'r, 'p>([h, k, radius_squared]: &'r [RationalRef<'p, 'p>; 3]) -> RationalCircleInput<'r, 'p, 'p> {
    RationalCircleInput { h, k, radius_squared }
}

fn rational<'p>(input: RationalInputLimbs<'p>, workspace: &mut [u32], bits: u64, cancel: CancellationToken<'_>) -> Result<RationalRef<'p, 'p>> {
    let natural = NaturalCapacity::for_max_bits(bits)?;
    let work = NaturalCapacity::for_max_bits(bits + 1)?;
    check_rational_input(input, workspace, &natural, &work, cancel)
}
