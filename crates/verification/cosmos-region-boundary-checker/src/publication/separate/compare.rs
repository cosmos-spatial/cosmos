use super::{bounds::small_ratio, super::{PublishedRegionEdge, PublishedRegionGeometry, RegionCoordinate, RegionPoint, RegionRational, payload::Payload}};
use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, CanonicalCarrier, PointInput, RationalCircleInput, RationalLineInput, SupportPredicates,
    check_quadratic_input, check_rational_input};
use cosmos_numeric::{NaturalCapacity, QuadraticBranch, QuadraticComparisonCapacity, RadicalRef, RationalRef, quadratic_comparison_capacity};
use cosmos_region_boundary::CanonicalLineComparison;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;
use core::mem::size_of;

/// 单份受控数值区顺序用于点、圆载体和规范直线键比较。
pub(in crate::publication) struct Keys<'l, 'c> {
    compare: QuadraticComparisonCapacity,
    line: Option<CanonicalLineComparison>,
    value: NaturalCapacity,
    scratch: NaturalCapacity,
    work: BudgetedScratch<'l, u32>,
    cancel: CancellationToken<'c>,
}

impl<'l, 'c> Keys<'l, 'c> {
    /// @brief 扫描两份只读来源的实际位长。资格外包的窄幅值不会限制真键比较。
    /// @complexity N 个实记录 O(N) 布局读取，L 为所有实际分量的最大位长，O(L) 位工作区。
    pub(in crate::publication) fn new(sources: &[Payload<'_>], ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Result<Self> {
        let mut bits = 1;
        let mut line_bits = 0;
        for source in sources {
            for id in 0..source.shape.points {
                observe(cancel)?;
                for axis in source.point(id)?.0 {
                    bits = bits.max(width(axis.center()));
                    if let Some((_, root)) = axis.radical() { bits = bits.max(width(root)); }
                }
            }
            for id in 0..source.shape.edges {
                observe(cancel)?;
                let geometry = source.edge(id)?.geometry;
                let [a, b, c] = terms(geometry);
                let h = width(a).max(width(b)).max(width(c));
                bits = bits.max(h);
                if matches!(geometry, PublishedRegionGeometry::Segment { .. }) { line_bits = line_bits.max(h); }
            }
        }
        Self::with_width(bits, line_bits, ledger, cancel)
    }

    pub(in crate::publication) fn for_arcs(bits: u64, ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Result<Self> {
        Self::with_width(bits, 0, ledger, cancel)
    }

    fn with_width(bits: u64, line_bits: u64, ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Result<Self> {
        let value = NaturalCapacity::for_max_bits(bits)?;
        let scratch = NaturalCapacity::for_max_bits(bits.checked_add(1).ok_or_else(capacity_error)?)?;
        let compare = quadratic_comparison_capacity(bits)?;
        let line = (line_bits != 0).then(|| CanonicalLineComparison::new(line_bits)).transpose()?;
        let words = compare.amplitude_layout().capacity().max(line.as_ref().map_or(0, CanonicalLineComparison::workspace_words))
            .max(scratch.limb_capacity().checked_mul(4).ok_or_else(capacity_error)?);
        let work = BudgetedScratch::try_allocate_filled(ledger, words, 0, cancel)?;
        Ok(Self { compare, line, value, scratch, work, cancel })
    }

    /// 按真实 (x,y) 字典序比较规范点，保留跨二次域的真实次序。
    pub(in crate::publication) fn points(&mut self, left: RegionPoint<'_>, right: RegionPoint<'_>) -> Result<Ordering> {
        observe(self.cancel)?;
        for (a, b) in left.0.into_iter().zip(right.0) {
            let order = if a.radical().is_none() && b.radical().is_none() {
                self.rat_cmp(a.center(), b.center())?
            } else { self.coordinate_cmp(a, b)? };
            if order != Ordering::Equal { return Ok(order); }
        }
        Ok(Ordering::Equal)
    }

    /// 已归并的点号直接提供有序端点的真比较。载体仍用规范 01 的全序。
    pub(in crate::publication) fn edges(
        &mut self, [a, b]: [&PublishedRegionEdge<'_>; 2], endpoints: [[usize; 2]; 2],
    ) -> Result<Ordering> {
        observe(self.cancel)?;
        use PublishedRegionGeometry::{Arc, Segment};
        let order = match (a.geometry, b.geometry) {
            (Segment { .. }, Arc { .. }) => Ordering::Less,
            (Arc { .. }, Segment { .. }) => Ordering::Greater,
            (Segment { .. }, Segment { .. }) => {
                let left = self.rationals(terms(a.geometry))?;
                let right = self.rationals(terms(b.geometry))?;
                let line = self.line.as_ref().ok_or_else(crate::error::rejected)?;
                let [a, b] = [rational_line(&left), rational_line(&right)];
                line.compare(a, b, self.work.as_mut_slice(), self.cancel)?
            }
            (Arc { .. }, Arc { .. }) => {
                // 圆键就是三个规范有理值。常用窄系数直接使用受检完整交叉乘积。
                let mut order = Ordering::Equal;
                for (a, b) in terms(a.geometry).into_iter().zip(terms(b.geometry)) {
                    order = self.rat_cmp(a, b)?;
                    if order != Ordering::Equal { break; }
                }
                order
            }
        };
        let [start, end] = endpoints;
        Ok(order.then_with(|| start.cmp(&end)).then_with(|| direction(a.geometry).cmp(&direction(b.geometry))))
    }

    pub(in crate::publication) fn rationals<'a>(&mut self, [a, b, c]: [RegionRational<'a>; 3]) -> Result<[RationalRef<'a, 'a>; 3]> {
        Ok([self.rational(a)?, self.rational(b)?, self.rational(c)?])
    }

    /// 从冻结点与原载体直接核对多字圆方程，独立于根轴构造。
    pub(in crate::publication) fn on_circle(&mut self, point: RegionPoint<'_>, circle: [RegionRational<'_>; 3]) -> Result<bool> {
        let [h, k, radius_squared] = self.rationals(circle)?;
        let [x, y] = [self.coordinate(point.0[0])?, self.coordinate(point.0[1])?];
        let [x, y] = [x.view(self.work.as_mut_slice(), self.cancel)?, y.view(self.work.as_mut_slice(), self.cancel)?];
        let carrier = CanonicalCarrier::Circle(RationalCircleInput { h: &h, k: &k, radius_squared: &radius_squared });
        SupportPredicates::new(self.work.as_mut_slice(), &self.compare, self.cancel)?
            .point_membership(PointInput { x: &x, y: &y }, carrier)
    }

    fn rational<'a>(&mut self, input: RegionRational<'a>) -> Result<RationalRef<'a, 'a>> {
        check_rational_input(input.into(), self.work.as_mut_slice(), &self.value, &self.scratch, self.cancel)
    }

    fn rat_cmp(&mut self, a: RegionRational<'_>, b: RegionRational<'_>) -> Result<Ordering> {
        if let (Some((a, q)), Some((b, r))) = (small_ratio(a), small_ratio(b)) {
            // 两幅值和分母各至多 64 位。异号无需乘，同号按绝对值比较后恢复方向。
            let sign = a.signum().cmp(&b.signum());
            if sign != Ordering::Equal { return Ok(sign); }
            let order = (a.unsigned_abs() * u128::from(r)).cmp(&(b.unsigned_abs() * u128::from(q)));
            return Ok(if a < 0 { order.reverse() } else { order });
        }
        let [a, b] = [self.rational(a)?, self.rational(b)?];
        let [a, b] = [cosmos_numeric::QuadraticRef::rational(&a), cosmos_numeric::QuadraticRef::rational(&b)];
        self.compare_scalars(RadicalRef::from(&a), RadicalRef::from(&b))
    }

    fn coordinate_cmp(&mut self, a: RegionCoordinate<'_>, b: RegionCoordinate<'_>) -> Result<Ordering> {
        let [a, b] = [self.coordinate(a)?, self.coordinate(b)?];
        let [a, b] = [a.view(self.work.as_mut_slice(), self.cancel)?, b.view(self.work.as_mut_slice(), self.cancel)?];
        self.compare_scalars(RadicalRef::from(&a), RadicalRef::from(&b))
    }

    fn compare_scalars(&mut self, a: RadicalRef<'_, '_, '_>, b: RadicalRef<'_, '_, '_>) -> Result<Ordering> {
        SupportPredicates::new(self.work.as_mut_slice(), &self.compare, self.cancel)?.scalars(a, b)
    }

    fn coordinate<'a>(&mut self, axis: RegionCoordinate<'a>) -> Result<Coordinate<'a>> {
        let center = self.rational(axis.center())?;
        let radical = axis.radical().map(|(branch, root)| self.rational(root).map(|value| (branch, value))).transpose()?;
        Ok(Coordinate { center, radical })
    }
}

struct Coordinate<'a> {
    center: RationalRef<'a, 'a>,
    radical: Option<(QuadraticBranch, RationalRef<'a, 'a>)>,
}

impl<'a> Coordinate<'a> {
    fn view<'s>(&'s self, work: &mut [u32], cancel: CancellationToken<'_>) -> Result<cosmos_numeric::QuadraticRef<'s, 'a, 'a>> {
        check_quadratic_input(&self.center, self.radical.as_ref().map(|(branch, value)| (*branch, value)), work, cancel)
    }
}

pub(in crate::publication) fn width(value: RegionRational<'_>) -> u64 {
    let bits = |words: &[u32]| words.last().map_or(0, |&top|
        (words.len() as u64 - 1) * 32 + u64::from(32 - top.leading_zeros()));
    bits(value.numerator_limbs()).max(bits(value.denominator_limbs()))
}

pub(in crate::publication) fn terms(geometry: PublishedRegionGeometry<'_>) -> [RegionRational<'_>; 3] {
    match geometry {
        PublishedRegionGeometry::Segment { a, b, c } => [a, b, c],
        PublishedRegionGeometry::Arc { h, k, radius_squared, .. } => [h, k, radius_squared],
    }
}

fn rational_line<'a, 'n>([a, b, c]: &'a [RationalRef<'n, 'n>; 3]) -> RationalLineInput<'a, 'n, 'n> {
    RationalLineInput { a, b, c }
}

fn direction(geometry: PublishedRegionGeometry<'_>) -> u8 {
    match geometry {
        PublishedRegionGeometry::Segment { .. } => 0,
        PublishedRegionGeometry::Arc { direction: ArcDirection::Clockwise, .. } => 1,
        PublishedRegionGeometry::Arc { direction: ArcDirection::Counterclockwise, .. } => 2,
    }
}

pub(in crate::publication) fn control_bytes() -> u64 {
    size_of::<([Keys<'_, '_>; 3], [Coordinate<'_>; 8], [RationalRef<'_, '_>; 24],
        [cosmos_numeric::QuadraticRef<'_, '_, '_>; 8], [CanonicalLineComparison; 4],
        [PublishedRegionEdge<'_>; 12], [RegionPoint<'_>; 12], [usize; 32])>() as u64
}
