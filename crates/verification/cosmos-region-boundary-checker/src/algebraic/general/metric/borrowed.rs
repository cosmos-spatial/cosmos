//! 以实际半开区间并集计入只读输入。计量地址在本次同步调用中有效。
use super::{AlgebraicDistanceSource, super::{PublishedErosionCurves, PublishedErosionPoints, nearest::DistanceSource}};
use crate::{PublishedAlgebraicRegion, error::capacity_error};
use cosmos_foundation::Result;
use core::mem::size_of_val;

// 普通区域交至多 9 段，普通线交 6 段，点集 3 段。
// 每侧最多 11 段。代数分维结果包含区域本体、边界及其控制、可选原料页及其控制，
// 余曲和孤点各有独立本体、冻结载荷和共享控制。普通精确点每侧至多 8 段幅值。
#[derive(Default)]
pub(super) struct Spans {
    ranges: [[usize; 2]; 22],
    count: usize,
}

/// @brief 借用总量只计每个实际字节一次，整载荷包括容量尾部及布局控制。
/// @complexity 最多 22 个半开区间，定容排序后线性归并，无需动态准入存储。
pub fn bytes(inputs: [AlgebraicDistanceSource<'_>; 2]) -> Result<u64> {
    let mut spans = Spans::default();
    for input in inputs { spans.add(input)?; }
    spans.union_size()
}

/// 一份已发布几何和最多八段有理幅值可能重叠。整值帧的临时字由固定控制覆盖。
pub(super) fn projection_bytes(
    source: AlgebraicDistanceSource<'_>, frame: Option<[cosmos_intersection::RationalInputLimbs<'_>; 4]>,
) -> Result<u64> {
    let mut spans = Spans::default();
    spans.add(source)?;
    if let Some(values) = frame {
        for r in values {
            spans.slice(r.numerator)?;
            spans.slice(r.denominator)?;
        }
    }
    spans.union_size()
}

impl Spans {
    fn add(&mut self, source: AlgebraicDistanceSource<'_>) -> Result<()> {
        use AlgebraicDistanceSource::*;
        match source {
            Ordinary(DistanceSource::Wire(w)) => self.owner(w, w.borrowed_allocation_ranges()?),
            Ordinary(DistanceSource::Region(r)) | Boundary(crate::PublishedRegionRef::Legacy(r)) =>
                self.owner(r, r.borrowed_allocation_ranges()?),
            OrdinaryRegionIntersection(r, c, p) => {
                self.owner(r, r.borrowed_allocation_ranges()?)?;
                self.owner(c, c.borrowed_allocation_ranges()?)?;
                self.owner(p, p.borrowed_allocation_ranges()?)
            }
            OrdinaryWireIntersection(w, p) => {
                self.owner(w, w.borrowed_allocation_ranges()?)?;
                self.owner(p, p.borrowed_allocation_ranges()?)
            }
            OrdinaryCurves(c) => self.owner(c, c.borrowed_allocation_ranges()?),
            OrdinaryRegionPoints(p) => self.owner(p, p.borrowed_allocation_ranges()?),
            OrdinaryWirePoints(p) => self.owner(p, p.borrowed_allocation_ranges()?),
            PointSet(p) => self.owner(p, p.borrowed_allocation_ranges()?),
            Ordinary(other) => {
                for point in other.exact_coordinates().into_iter().flatten() {
                    for term in [Some(point.center), point.radical.map(|(_, radicand)| radicand)].into_iter().flatten() {
                        self.slice(term.numerator)?;
                        self.slice(term.denominator)?;
                    }
                }
                Ok(())
            }
            Region(region) | Boundary(crate::PublishedRegionRef::Algebraic(region)) => self.algebraic_region(region),
            Inset(region, curves, points) | OrdinaryIntersection(region, curves, points) => {
                self.algebraic_region(region)?;
                self.curves(curves)?;
                self.points(points)
            }
            WireIntersection(curves, points) => {
                self.curves(curves)?;
                self.points(points)
            }
            Curves(curves) => self.curves(curves),
            IsolatedPoints(points) => self.points(points),
            PointView(point) => {
                // 根数已按值保存于视图描述符。后续只借真实系数记录。
                for axis in point { self.slice(axis.0.raw_words())?; }
                Ok(())
            }
            Point(_) | Segment(_) | Empty => Ok(()),
        }
    }

    fn curves(&mut self, curves: &PublishedErosionCurves) -> Result<()> {
        self.object(curves)?;
        self.extend(curves.borrowed_allocation_ranges()?)
    }

    fn points(&mut self, points: &PublishedErosionPoints) -> Result<()> {
        self.object(points)?;
        self.extend(points.borrowed_allocation_ranges()?)
    }

    fn algebraic_region(&mut self, region: &PublishedAlgebraicRegion) -> Result<()> {
        self.object(region)?;
        self.extend(region.borrowed_allocation_ranges()?)
    }

    /// 本体可不同而冻结页相同。先保存实际地址，统一在 union_size 处去重。
    fn owner<T>(&mut self, value: &T, ranges: [[usize; 2]; 2]) -> Result<()> {
        self.object(value)?;
        self.extend(ranges)
    }

    fn object<T>(&mut self, value: &T) -> Result<()> {
        self.range(core::ptr::from_ref(value).addr(), size_of_val(value))
    }

    fn slice(&mut self, words: &[u32]) -> Result<()> {
        self.range(words.as_ptr().addr(), size_of_val(words))
    }

    fn range(&mut self, start: usize, length: usize) -> Result<()> {
        let end = start.checked_add(length).ok_or_else(capacity_error)?;
        self.push([start, end])
    }

    fn extend<const N: usize>(&mut self, ranges: [[usize; 2]; N]) -> Result<()> {
        for range in ranges { self.push(range)?; }
        Ok(())
    }

    fn push(&mut self, [start, end]: [usize; 2]) -> Result<()> {
        if start == end { return Ok(()); }
        crate::error::require(start < end)?;
        *self.ranges.get_mut(self.count).ok_or_else(capacity_error)? = [start, end];
        self.count += 1;
        Ok(())
    }

    fn union_size(&mut self) -> Result<u64> {
        let ranges = &mut self.ranges[..self.count];
        ranges.sort_unstable();
        let (mut total, mut end) = (0usize, 0usize);
        for &[start, stop] in ranges.iter() {
            total = total.checked_add(stop.saturating_sub(start.max(end))).ok_or_else(capacity_error)?;
            end = end.max(stop);
        }
        u64::try_from(total).map_err(|_| capacity_error())
    }
}
