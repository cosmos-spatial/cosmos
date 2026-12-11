use super::{numeric::{Read, circle, point_view}, points::Points, super::PublishedRegionGeometry};
use crate::error::{rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    ArcDirection, FragmentPointLocation, PrimitiveFragment, QualifiedFragment, SupportPredicates,
};
use cosmos_numeric::{QuadraticComparisonCapacity, quadratic_comparison_capacity};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

/// 共用实际点与载体许可。生产使用从有向起点开始的圆序，核验复用独立有向片段成员入口。
pub(super) struct SplitWork<'l, 'c> {
    pub(super) read: Read<'l, 'c>,
    cap: QuadraticComparisonCapacity,
    work: BudgetedScratch<'l, u32>,
    cancel: CancellationToken<'c>,
}

impl<'l, 'c> SplitWork<'l, 'c> {
    pub(super) fn new(bits: u64, ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Result<Self> {
        let cap = quadratic_comparison_capacity(bits)?;
        let work = BudgetedScratch::try_allocate_filled(ledger, cap.amplitude_layout().capacity(), 0, cancel)?;
        Ok(Self { read: Read::new(bits, ledger, cancel)?, cap, work, cancel })
    }

    fn order(
        &mut self, points: &Points<'_, '_>, geometry: PublishedRegionGeometry<'_>, from: u32, a: u32, b: u32,
    ) -> Result<Ordering> {
        let PublishedRegionGeometry::Arc { direction, .. } = geometry else { return Err(rejected()); };
        let terms = self.read.geometry(geometry)?;
        let [p, q, r] = [self.read.point(points.point(from)?)?, self.read.point(points.point(a)?)?,
            self.read.point(points.point(b)?)?];
        let [p, q, r] = [p.view(&mut self.read)?, q.view(&mut self.read)?, r.view(&mut self.read)?];
        let [p, q, r] = [point_view(&p), point_view(&q), point_view(&r)];
        let mut predicates = SupportPredicates::new(self.work.as_mut_slice(), &self.cap, self.cancel)?;
        let circle = Some(circle(&terms));
        let mut compare = |a, b| {
            let order = predicates.points(a, b, circle)?;
            Ok::<_, cosmos_foundation::Error>(if matches!(direction, ArcDirection::Clockwise) { order.reverse() } else { order })
        };
        let left = compare(q, p)? == Ordering::Less;
        let right = compare(r, p)? == Ordering::Less;
        if left == right { compare(q, r) } else { Ok(left.cmp(&right)) }
    }

    /// 仅访问在同一已检圆上的两端和目标锚点。返回有向次序的严格内部锚点。
    pub(super) fn cuts(
        &mut self, points: &Points<'_, '_>, geometry: PublishedRegionGeometry<'_>,
        [start, end]: [u32; 2], anchors: [u32; 2],
    ) -> Result<[Option<u32>; 2]> {
        let mut cuts = [None; 2];
        let mut count = 0;
        for anchor in anchors {
            if anchor != start && anchor != end && self.order(points, geometry, start, anchor, end)? == Ordering::Less {
                cuts[count] = Some(anchor);
                count += 1;
            }
        }
        if let [Some(a), Some(b)] = cuts
            && self.order(points, geometry, start, a, b)? == Ordering::Greater
        {
            cuts.swap(0, 1);
        }
        Ok(cuts)
    }

    /// 独立验证完整弧对每个新锚点的成员关系。按候选次序从剩余弧依次剥去前段，
    /// 每次严格内部切分都要成立，避免两个切点在补弧、颠倒或重复发生。
    pub(super) fn check(
        &mut self, points: &Points<'_, '_>, geometry: PublishedRegionGeometry<'_>,
        [start, end]: [u32; 2], anchors: [u32; 2], cuts: [Option<u32>; 2],
    ) -> Result<()> {
        let PublishedRegionGeometry::Arc { direction, .. } = geometry else { return Err(rejected()); };
        let terms = self.read.geometry(geometry)?;
        let [p, q, a, b] = [self.read.point(points.point(start)?)?, self.read.point(points.point(end)?)?,
            self.read.point(points.point(anchors[0])?)?, self.read.point(points.point(anchors[1])?)?];
        let [p, q, a, b] = [p.view(&mut self.read)?, q.view(&mut self.read)?, a.view(&mut self.read)?, b.view(&mut self.read)?];
        let [p, q, a, b] = [point_view(&p), point_view(&q), point_view(&a), point_view(&b)];
        let primitive = PrimitiveFragment::Arc { circle: circle(&terms), endpoints: [p, q], direction };
        let fragment = QualifiedFragment::validate(primitive, self.work.as_mut_slice(), &self.cap, self.cancel)?;
        for (id, view) in [(anchors[0], a), (anchors[1], b)] {
            let location = fragment.locate_point(view, self.work.as_mut_slice(), &self.cap, self.cancel)?;
            require(cuts.contains(&Some(id)) == matches!(location, FragmentPointLocation::Interior))?;
        }
        let mut remaining = fragment;
        for cut in cuts.into_iter().flatten() {
            let cut = if cut == anchors[0] { a } else if cut == anchors[1] { b } else { return Err(rejected()); };
            let [_, rest] = remaining.split_at(cut, self.work.as_mut_slice(), &self.cap, self.cancel)?;
            remaining = rest;
        }
        Ok(())
    }
}
