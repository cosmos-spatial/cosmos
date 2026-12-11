use super::{draft::CheckedImage, numeric::{Image, Read, circle, point_view}, super::{
    PublishedRegionGeometry, RegionRational, encode::Writer, payload::Payload, separate::compare::terms, shape::Shape,
}};
use crate::error::{capacity_error, observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, CanonicalCarrier, SupportPredicates};
use cosmos_numeric::quadratic_comparison_capacity;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::{cmp::Ordering, mem::discriminant, ops::Range};

pub(super) struct Circles<'l> {
    full: BudgetedScratch<'l, [usize; 2]>,
    required: BudgetedScratch<'l, u8>,
}

impl<'l> Circles<'l> {
    /// @brief 在实际源载体分组上识别整圆和几何必要顶点。
    /// @pre 源区域已发布，开边无重叠且按载体、端点和方向稳定排序。
    /// 各载体在端点处的顺逆两个局部芽恰成对时，闭区间并集在圆中既闭又开。
    /// 多游走或材料接触不会改变同一圆上的该证明。全局度数为二且只见该载体时才移除旧缝。
    /// @complexity E 条边、P 个点、L 个幅值字，O(E+P+L) 时间和 O(E+P) 个受控槽。
    pub(super) fn classify(source: &Payload<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<Self> {
        let points = source.shape.points;
        let edges = source.shape.edges;
        let mut degree = BudgetedScratch::try_allocate_filled(ledger, points, 0u32, cancel)?;
        let mut germs = BudgetedScratch::try_allocate_filled(ledger, points, 0u8, cancel)?;
        let mut required = BudgetedScratch::try_allocate_filled(ledger, points, 1u8, cancel)?;
        let mut full = BudgetedScratch::try_allocate(ledger, edges / 2)?;
        for e in 0..edges {
            observe(cancel)?;
            for id in source.edge(e)?.endpoints {
                let slot = degree.as_mut_slice().get_mut(id).ok_or_else(rejected)?;
                *slot = slot.checked_add(1).ok_or_else(capacity_error)?;
            }
        }
        let mut first = 0;
        while first < edges {
            observe(cancel)?;
            let edge = source.edge(first)?;
            if matches!(edge.geometry, PublishedRegionGeometry::Segment { .. }) {
                first += 1;
                continue;
            }
            let mut end = first + 1;
            while end < edges && same_carrier(edge.geometry, source.edge(end)?.geometry, cancel)? {
                end += 1;
            }
            for e in first..end {
                observe(cancel)?;
                let edge = source.edge(e)?;
                let clockwise = matches!(edge.geometry, PublishedRegionGeometry::Arc { direction: ArcDirection::Clockwise, .. });
                for (side, id) in edge.endpoints.into_iter().enumerate() {
                    let mask = 1 << (side ^ usize::from(clockwise));
                    let current = &mut germs.as_mut_slice()[id];
                    require(*current & mask == 0)?;
                    *current |= mask;
                }
            }
            let mut complete = true;
            for e in first..end {
                observe(cancel)?;
                for id in source.edge(e)?.endpoints {
                    complete &= germs.as_slice()[id] == 3;
                }
            }
            if complete { full.push([first, end])?; }
            for e in first..end {
                observe(cancel)?;
                for id in source.edge(e)?.endpoints {
                    germs.as_mut_slice()[id] = 0;
                    if complete && degree.as_slice()[id] == 2 {
                        required.as_mut_slice()[id] = 0;
                    }
                }
            }
            first = end;
        }
        Ok(Self { full, required })
    }

    pub(super) fn count(&self) -> usize { self.full.as_slice().len() }

    pub(super) fn required(&self, point: usize) -> Result<bool> {
        self.required.as_slice().get(point).map(|&mark| mark != 0).ok_or_else(rejected)
    }

    pub(super) fn ranges(&self) -> impl ExactSizeIterator<Item = Range<usize>> + '_ {
        self.full.as_slice().iter().map(|&[a, b]| a..b)
    }
}

pub(super) struct Anchors<'l> {
    words: BudgetedScratch<'l, u32>,
    shape: Shape,
}

impl<'l> Anchors<'l> {
    pub(super) fn build(
        full: &Circles<'_>, image: &CheckedImage<'_>, read: &mut Read<'_, '_>,
        numeric: &mut Image<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let count = full.count().checked_mul(2).ok_or_else(capacity_error)?;
        let shape = Shape::points_only(count);
        let words = write(full, image, read, numeric, None, cancel)?;
        let mut buffer = BudgetedScratch::try_allocate_filled(ledger, words, 0, cancel)?;
        require(write(full, image, read, numeric, Some(buffer.as_mut_slice()), cancel)? == words)?;
        Ok(Self { words: buffer, shape })
    }

    pub(super) fn payload(&self) -> Payload<'_> {
        Payload { shape: self.shape, words: self.words.as_slice() }
    }

    /// 每对锚点必须关联同一个已验圆并分别位于水平中心线的左右侧。
    /// 该代数关系唯一确定两点，和候选的开方/编码构造方法无关。
    pub(super) fn verify(
        &self, circles: &Circles<'_>, image: &CheckedImage<'_>, bits: u64, read: &mut Read<'_, '_>,
        ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<()> {
        let data = self.payload();
        data.verify_directory()?;
        require(data.shape.points == circles.count() * 2)?;
        if data.shape.points == 0 { return Ok(()); }
        let cap = quadratic_comparison_capacity(bits)?;
        let mut work = BudgetedScratch::try_allocate_filled(ledger, cap.amplitude_layout().capacity(), 0, cancel)?;
        let mut predicates = SupportPredicates::new(work.as_mut_slice(), &cap, cancel)?;
        for (group, range) in circles.ranges().enumerate() {
            observe(cancel)?;
            let values = read.geometry(image.data.edge(range.start)?.geometry)?;
            let circle = circle(&values);
            for (offset, expected) in [Ordering::Less, Ordering::Greater].into_iter().enumerate() {
                let point = read.point(data.point(2 * group + offset)?)?;
                let point = point.view(read)?;
                let point = point_view(&point);
                require(predicates.point_membership(point, CanonicalCarrier::Circle(circle))?
                    && predicates.horizontal_extreme(point, circle)? == Some(expected))?;
            }
        }
        Ok(())
    }
}

fn write(
    full: &Circles<'_>, image: &CheckedImage<'_>, read: &mut Read<'_, '_>, numeric: &mut Image<'_>,
    output: Option<&mut [u32]>, cancel: CancellationToken<'_>,
) -> Result<usize> {
    let count = full.count().checked_mul(2).ok_or_else(capacity_error)?;
    let mut writer = Writer::new(output, count, cancel);
    for range in full.ranges() {
        let edge = image.data.edge(range.start)?;
        let coefficients = read.geometry(edge.geometry)?;
        for right in [false, true] {
            writer.begin_record()?;
            numeric.anchor(circle(&coefficients), right, &mut writer, cancel)?;
        }
    }
    let (records, words) = writer.finish()?;
    require(records == count)?;
    Ok(words)
}

pub(super) fn same_carrier(
    a: PublishedRegionGeometry<'_>, b: PublishedRegionGeometry<'_>, cancel: CancellationToken<'_>,
) -> Result<bool> {
    if discriminant(&a) != discriminant(&b) { return Ok(false); }
    for (a, b) in terms(a).into_iter().zip(terms(b)) {
        if !same_rational_words(a, b, cancel)? { return Ok(false); }
    }
    Ok(true)
}

fn same_rational_words(a: RegionRational<'_>, b: RegionRational<'_>, cancel: CancellationToken<'_>) -> Result<bool> {
    if discriminant(&a.sign()) != discriminant(&b.sign()) { return Ok(false); }
    for (x, y) in [(a.numerator_limbs(), b.numerator_limbs()), (a.denominator_limbs(), b.denominator_limbs())] {
        if x.len() != y.len() { return Ok(false); }
        for (x, y) in x.chunks(256).zip(y.chunks(256)) {
            observe(cancel)?;
            if x != y { return Ok(false); }
        }
    }
    Ok(true)
}
