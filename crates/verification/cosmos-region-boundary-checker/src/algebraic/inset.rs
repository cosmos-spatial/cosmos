use super::{AlgebraicBoundaryPiece, AlgebraicCoordinate, AlgebraicPoint, AlgebraicSegment,
    PublishedAlgebraicRegion, verify::visit_convex_source};
use crate::{error::{capacity_error, observe, rejected, require}, region_boolean::WORKING_SET_LIMIT};
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Frozen};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::inset::{Coordinate, Cut, Exact, Line, build_envelope, project, visit_active};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger, resource_entry_control_cost,
    shared_result_control_cost};
use core::{cmp::Ordering::{self, Equal, Greater, Less}, mem::{size_of, size_of_val}};

mod certificate;
mod result;
use certificate::Certificate;
use result::Pending;
pub use result::{AlgebraicClosedSegment, PublishedConvexInset};

pub fn publish_convex_inset(
    source: &[Point], radius: u32, cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedConvexInset> {
    run(source, radius, cancel, outer, WORKING_SET_LIMIT, || {})
}

fn run(
    source: &[Point], radius: u32, cancel: CancellationToken<'_>, outer: u64, limit: u64,
    before_commit: impl FnOnce(),
) -> Result<PublishedConvexInset> {
    observe(cancel)?;
    if !(3..=super::publication::MAX_VERTICES).contains(&source.len()) {
        let code = if source.len() < 3 { ErrorCode::ContractMismatch } else { ErrorCode::InputSizeExceeded };
        return Err(input_error(code));
    }
    let borrowed = (size_of_val(source) as u64).checked_add(size_of::<CancellationState>() as u64)
        .ok_or_else(capacity_error)?;
    let fixed = controls()?.checked_add(outer).ok_or_else(capacity_error)?;
    let ledger = ResourceLedger::new(borrowed, fixed, limit, limit)?;
    let result = prepare(source, radius, &ledger, cancel).and_then(|prepared| {
        before_commit();
        observe(cancel)?;
        Ok(match prepared {
            Pending::Empty => PublishedConvexInset::Empty,
            Pending::Point(point) => PublishedConvexInset::Point(point),
            Pending::Segment(segment) => PublishedConvexInset::Segment(segment),
            Pending::Area(frozen) => {
                let shared = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
                observe(cancel)?;
                let words = shared.finish_for_return().map_err(|(error, _)| error)?;
                PublishedConvexInset::Area(PublishedAlgebraicRegion::from_inset(words, radius))
            },
        })
    });
    if !matches!(result, Ok(PublishedConvexInset::Area(_))) { ledger.seal()?; }
    result
}

/// @brief 在同一账目生成并核验两侧包络、完整投影及独立结果。
/// @complexity n 原边用 O(n log(n+1)) 次精确比较和 O(n) 暂存，固定宽数值空间在调用内复用。
fn prepare<'l>(
    points: &[Point], r: u32, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Pending<'l>> {
    let mut source = BudgetedScratch::try_allocate(ledger, points.len())?;
    let mut first = None;
    let mut previous = None;
    let mut xmax = i32::MIN;
    // 源线直接由独立验证后的相邻原角点生成，源索引在候选排序期间保持不动。
    visit_convex_source(points, cancel, |i, p| {
        let next = [p.x(), p.y()];
        xmax = xmax.max(p.x());
        if let Some(prev) = previous {
            source.push(Line::from_points(prev, next, i - 1)?)?;
        } else {
            first = Some(next);
        }
        previous = Some(next);
        Ok(())
    }).map_err(|e| if e.code == ErrorCode::CandidateRejected { input_error(ErrorCode::ContractMismatch) } else { e })?;
    let first = first.ok_or_else(rejected)?;
    let close = Line::from_points(previous.ok_or_else(rejected)?, first, source.as_slice().len())?;
    source.push(close)?;
    let source = source.as_slice();
    let strip = [Line::vertical(first[0], false), Line::vertical(xmax, true)];
    let mut counts = [0usize; 2];
    for &line in source {
        observe(cancel)?;
        if line.side() != 0 { counts[usize::from(line.side() < 0)] += 1; }
    }
    let [lo, hi] = counts.map(|n| BudgetedScratch::try_allocate(ledger, n));
    let (mut lo, mut hi) = (lo?, hi?);
    for &line in source {
        observe(cancel)?;
        match line.side().cmp(&0) {
            Less => hi.push(line)?,
            Greater => lo.push(line)?,
            Equal => require(strip.iter().any(|v| v.parts() == line.parts()))?,
        }
    }
    let mut exact = Exact::new(ledger, cancel)?;
    let lower = build_envelope(lo.as_mut_slice(), false, r, ledger, &mut exact)?;
    let upper = build_envelope(hi.as_mut_slice(), true, r, ledger, &mut exact)?;
    drop((lo, hi));

    let certificate = Certificate { source, lower: lower.as_slice(), upper: upper.as_slice(), strip, r };
    let claim = project(certificate.lower, certificate.upper, strip, r, &mut exact)?;
    let Some((start, end, area)) = certificate.verify(claim, &mut exact)? else {
        return Ok(Pending::Empty);
    };
    if !area {
        let first = exact_point(start.cut.point(start.l, r)?);
        if exact.compare(start.x, end.x)? == Equal {
            if start.gap == Equal { return Ok(Pending::Point(first)); }
            let Cut::Vertical(_) = start.cut else { return Err(rejected()); };
            return Ok(Pending::Segment(AlgebraicClosedSegment::new([first, exact_point(start.cut.point(start.u, r)?)])));
        }
        return Ok(Pending::Segment(AlgebraicClosedSegment::new([first, exact_point(end.cut.point(end.l, r)?)])));
    }

    let mut count = 0usize;
    visit_active(certificate.lower, certificate.upper, start.cut, end.cut, r, &mut exact, |_| {
        count += 1;
        Ok(())
    })?;
    require((3..=source.len()).contains(&count))?;
    let length = count.checked_mul(3).ok_or_else(capacity_error)?;
    let mut words = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(length as u64)?)?;
    let mut write = words.loan();
    visit_active(certificate.lower, certificate.upper, start.cut, end.cut, r, &mut exact, |line| {
        for word in line.parts() { write.append(word as u64)?; }
        Ok(())
    })?;
    let words = words.freeze(length).map_err(|(error, _)| error)?;
    certificate.verify_words(words.as_slice(), start, end, &mut exact)?;
    Ok(Pending::Area(words))
}

pub(super) fn load_line(words: &[u64], index: usize) -> Option<Line> {
    let offset = index.checked_mul(3)?;
    let [a, b, c] = <[u64; 3]>::try_from(words.get(offset..offset.checked_add(3)?)?).ok()?;
    Line::from_parts([a as i64, b as i64, c as i64])
}

pub(super) fn piece(words: &[u64], r: u32, index: usize) -> Option<AlgebraicBoundaryPiece> {
    let len = words.len() / 3;
    if index >= len { return None; }
    let line = load_line(words, index)?;
    let prior = load_line(words, (index + len - 1) % len)?;
    let next = load_line(words, (index + 1) % len)?;
    let [a, b, c] = line.parts();
    let d = line.norm_squared();
    let endpoints = [exact_point(prior.intersection(line, r)?), exact_point(line.intersection(next, r)?)];
    Some(AlgebraicBoundaryPiece::Segment(AlgebraicSegment::new(
        [a, b].map(AlgebraicCoordinate::integer),
        AlgebraicCoordinate::expression(c, i128::from(r) * i128::from(d), d),
        endpoints,
    )))
}

pub(super) fn locate(words: &[u64], r: u32, p: Point, cancel: CancellationToken<'_>) -> Result<Ordering> {
    observe(cancel)?;
    let mut location = Greater;
    for i in 0..words.len() / 3 {
        observe(cancel)?;
        let line = load_line(words, i).ok_or_else(rejected)?;
        location = location.min(line.locate([p.x(), p.y()], r));
        if location == Less { break; }
    }
    Ok(location)
}

fn exact_point([x, y]: [Coordinate; 2]) -> AlgebraicPoint {
    AlgebraicPoint::new(AlgebraicCoordinate::from_inset(x), AlgebraicCoordinate::from_inset(y))
}

fn input_error(code: ErrorCode) -> Error {
    Error { code, stage: Some(ErrorStage::InputValidation), input_index: None }
}

fn controls() -> Result<u64> {
    let fixed = size_of::<(
        [ResourceLedger; 2], [BudgetedScratch<'_, Line>; 8], [Exact<'_, '_>; 2],
        [Line; 40], [Coordinate; 30], [Cut; 22], [certificate::Bound; 12],
        [usize; 36], [i128; 24], [CancellationToken<'_>; 16],
        [Option<Pending<'_>>; 4], [Result<PublishedConvexInset>; 4],
        [Result<BudgetedBuffer<'_, u64, Frozen>>; 3], [AlgebraicBoundaryPiece; 4],
    )>() as u64;
    let numeric = Exact::control_bytes();
    let entry = resource_entry_control_cost::<u64>()?;
    let publication = shared_result_control_cost::<u64>()?;
    fixed.checked_add(numeric).and_then(|n| n.checked_add(entry))
        .and_then(|n| n.checked_add(publication)).ok_or_else(capacity_error)
}

#[cfg(test)]
#[path = "inset/tests.rs"]
mod tests;
