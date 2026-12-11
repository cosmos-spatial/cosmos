use super::{AlgebraicBoundaryPiece, AlgebraicCoordinate, PublishedAlgebraicRegion};
use crate::{
    PublishedRegion, error::{capacity_error, observe, rejected, require},
    publication::PreparedRegion,
    region_boolean::{WORKING_SET_LIMIT, geometry_control_bytes, prepare_accounted_strict_contours,
        publish_raw_directed_region_with_outer_control},
};
use cosmos_foundation::{CancellationState, CancellationToken, Result};
use cosmos_intersection::{ArcDirection, ContourClosure, ContourInput, PointInput, PrimitiveFragment,
    RationalCircleInput, RationalLineInput};
use cosmos_numeric::{QuadraticRef, RationalRef};
use cosmos_runtime::{BudgetedScratch, ResourceLedger, resource_entry_control_cost};
use core::mem::size_of;

mod rational_words;
use rational_words::RationalWords;

type Words = [RationalWords; 7];
type Rationals<'w> = [RationalRef<'w, 'w>; 7];
type Points<'r, 'w> = [QuadraticRef<'r, 'w, 'w>; 4];

impl PublishedAlgebraicRegion {
    /// @brief 精确检验完整边界是否可落入旧有线圆载体域，随后沿旧 Region 签发。
    /// @return `Ok(None)` 表示几何超域。取消、表示容量、预算与实际申请失败保持各自错误。
    /// @post 一份账目覆盖冻结输入、各层分配、排列与签发；所有适配先归还再终裁。
    /// @complexity M 为边界片段数。准入和转接 O(M)，动态转接空间 O(M)。
    /// 完整精确排列另按真实候选以及数值位长计量。
    /// @thread_safety 输入只读，临时所有者和账目由本次调用独占。
    pub fn to_region(&self, cancel: CancellationToken<'_>, outer_control: u64) -> Result<Option<PublishedRegion>> {
        if let Some(packed) = self.general() {
            return super::general::convert(packed?,self.borrowed_bytes()?,outer_control,cancel);
        }
        if self.piece_count() == 0 {
            let outer = outer_control.checked_add(self.borrowed_bytes()?).ok_or_else(capacity_error)?;
            return publish_raw_directed_region_with_outer_control(&[], cancel, outer).map(Some);
        }
        self.convert(cancel, outer_control, WORKING_SET_LIMIT, || {})
    }

    fn convert(
        &self, cancel: CancellationToken<'_>, outer: u64, limit: u64, before_commit: impl FnOnce(),
    ) -> Result<Option<PublishedRegion>> {
        observe(cancel)?;
        let fixed = controls()?.checked_add(outer).ok_or_else(capacity_error)?;
        let borrowed = self.borrowed_bytes()?.checked_add(size_of::<CancellationState>() as u64)
            .ok_or_else(capacity_error)?;
        let ledger = ResourceLedger::new(borrowed, fixed, limit, limit)?;
        let converted = self.prepare_conversion(&ledger, cancel).and_then(|candidate| {
            before_commit();
            match candidate {
                Some(candidate) => candidate.finish(cancel).map(Some),
                None => { observe(cancel)?; Ok(None) }
            }
        });
        if !matches!(converted, Ok(Some(_))) { ledger.seal()?; }
        converted
    }

    fn prepare_conversion<'l>(
        &self, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Option<PreparedRegion<'l>>> {
        let count = self.piece_count();
        // 对圆盘外扩，非平方的线支必含非零无理部分；一个非零开段不能被有限条
        // 有理直线或圆覆盖。全体载线有理时，同一法向生成的全部切点也有理。
        for i in 0..count {
            observe(cancel)?;
            if let AlgebraicBoundaryPiece::Segment(segment) = self.piece(i).ok_or_else(rejected)?
                && segment.offset().rational_fraction().is_none()
            {
                return Ok(None);
            }
        }
        let mut words = BudgetedScratch::<Words>::try_allocate(ledger, count)?;
        let mut widths = [1, 1];
        for i in 0..count {
            observe(cancel)?;
            let input = scalars(self.piece(i).ok_or_else(rejected)?)?;
            let mut row = [RationalWords::ZERO; 7];
            for (j, value) in input.into_iter().enumerate() {
                let rational = RationalWords::encode(value)?;
                let role = usize::from(j >= 3);
                widths[role] = widths[role].max(rational.bits());
                row[j] = rational;
            }
            words.push(row)?;
        }

        let mut rationals = BudgetedScratch::<Rationals<'_>>::try_allocate(ledger, count)?;
        for row in words.as_slice() {
            observe(cancel)?;
            let [a, b, c, x, y, u, v] = row.each_ref().map(|word| word.view(cancel));
            rationals.push([a?, b?, c?, x?, y?, u?, v?])?;
        }
        let mut points = BudgetedScratch::<Points<'_, '_>>::try_allocate(ledger, count)?;
        for [_, _, _, x, y, u, v] in rationals.as_slice() {
            observe(cancel)?;
            points.push([x, y, u, v].map(QuadraticRef::rational))?;
        }
        let mut fragments = BudgetedScratch::try_allocate(ledger, count)?;
        for (i, ([a, b, c, ..], [x, y, u, v])) in rationals.as_slice().iter().zip(points.as_slice()).enumerate() {
            observe(cancel)?;
            let piece = self.piece(i).ok_or_else(rejected)?;
            let endpoints = [PointInput { x, y }, PointInput { x: u, y: v }];
            let fragment = match piece {
                AlgebraicBoundaryPiece::Arc(arc) => PrimitiveFragment::Arc {
                    circle: RationalCircleInput { h: a, k: b, radius_squared: c },
                    endpoints, direction: arc.direction(),
                },
                AlgebraicBoundaryPiece::Segment(_) => PrimitiveFragment::Segment {
                    line: RationalLineInput { a, b, c }, endpoints,
                },
                AlgebraicBoundaryPiece::Expanded => return Err(rejected()),
            };
            verify_fragment(fragment, piece)?;
            fragments.push(fragment)?;
        }
        let contours = [ContourInput { fragments: fragments.as_slice(), closure: ContourClosure::Closed }];
        prepare_accounted_strict_contours(&contours, count, widths, ledger, cancel).map(Some)
    }
}

fn scalars(piece: AlgebraicBoundaryPiece) -> Result<[AlgebraicCoordinate; 7]> {
    let ([a, b, c], [start, end]) = match piece {
        AlgebraicBoundaryPiece::Segment(segment) => {
            let [a, b] = segment.normal();
            let (constant, numerator, radicand) = segment.offset().radical_quotient().ok_or_else(rejected)?;
            // Region 的输入等式为 ax+by+c=0。
            ([a, b, AlgebraicCoordinate::expression(-constant, -numerator, radicand)], segment.endpoints())
        },
        AlgebraicBoundaryPiece::Arc(arc) => {
            let [h, k] = arc.center().coordinates();
            let (base, numerator, _) = arc.radius().radical_quotient().ok_or_else(rejected)?;
            require(base > 0 && numerator == 0)?;
            ([h, k, AlgebraicCoordinate::expression(0, i128::from(base).pow(2), 1)], arc.endpoints())
        },
        AlgebraicBoundaryPiece::Expanded => return Err(rejected()),
    };
    let [x, y] = start.coordinates();
    let [u, v] = end.coordinates();
    Ok([a, b, c, x, y, u, v])
}

fn verify_fragment(
    fragment: PrimitiveFragment<'_, '_, '_>, source: AlgebraicBoundaryPiece,
) -> Result<()> {
    let (actual, exact) = match (fragment, source) {
        (PrimitiveFragment::Segment { line, endpoints },
            AlgebraicBoundaryPiece::Segment(segment)) => {
            let [a, b] = segment.normal();
            require(RationalWords::matches(line.a, a, 1)?
                && RationalWords::matches(line.b, b, 1)?
                && RationalWords::matches(line.c, segment.offset(), -1)?)?;
            (endpoints, segment.endpoints())
        },
        (PrimitiveFragment::Arc { circle, endpoints, direction },
            AlgebraicBoundaryPiece::Arc(arc)) => {
            require(matches!((direction, arc.direction()),
                (ArcDirection::Counterclockwise, ArcDirection::Counterclockwise)
                | (ArcDirection::Clockwise, ArcDirection::Clockwise)))?;
            let [h, k] = arc.center().coordinates();
            require(RationalWords::matches(circle.h, h, 1)?
                && RationalWords::matches(circle.k, k, 1)?
                && RationalWords::matches_squared_radius(circle.radius_squared, arc.radius())?)?;
            (endpoints, arc.endpoints())
        },
        _ => return Err(rejected()),
    };
    for (p, q) in actual.into_iter().zip(exact) {
        require(p.x.radicand().is_none() && p.y.radicand().is_none())?;
        let [x, y] = q.coordinates();
        require(RationalWords::matches(p.x.center(), x, 1)?
            && RationalWords::matches(p.y.center(), y, 1)?)?;
    }
    Ok(())
}

fn controls() -> Result<u64> {
    fn owner<T>() -> usize {
        size_of::<(BudgetedScratch<'_, T>, Result<BudgetedScratch<'_, T>>, [T; 2])>()
    }
    let owners = owner::<Words>() + owner::<Rationals<'_>>() + owner::<Points<'_, '_>>()
        + owner::<PrimitiveFragment<'_, '_, '_>>();
    let adapter = size_of::<(
        [ResourceLedger; 2], [usize; 12], [u64; 14], [i128; 18], [u32; 42], [Result<()>; 8],
        [Result<RationalRef<'_, '_>>; 8], [AlgebraicBoundaryPiece; 6],
        [[AlgebraicCoordinate; 7]; 4], [ContourInput<'_, '_, '_>; 3],
        [CancellationToken<'_>; 8], [Result<Option<PreparedRegion<'_>>>; 3],
        [Result<Option<PublishedRegion>>; 3],
    )>();
    let runtime = resource_entry_control_cost::<u32>()?;
    geometry_control_bytes()?.checked_add((owners + adapter) as u64)
        .and_then(|n| n.checked_add(runtime)).ok_or_else(capacity_error)
}

#[cfg(test)]
#[path = "conversion_tests.rs"]
mod tests;
