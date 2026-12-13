//! 对原行程片逐个建盒。只有目标侧按自身净距扩张，保留两轴相等的闭边界。

use super::{RoutePiece, collect};
use crate::clearance_bounds::verify_support_box;
use crate::closed_boxes::{Orders, Source};
use crate::closed_counts;
use crate::error::{cancel_at, capacity_error, observe, rejected, require};
use crate::segment_profile::{ClearanceObstacle, ClearanceSupport};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_region_boundary::{arc_profile::CircularSource, clearance_bounds::Bounds};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

fn build<'l>(
    pieces: &[RoutePiece], targets: &[ClearanceObstacle], ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<Orders<'l>> {
    let len = pieces.len().checked_add(targets.len()).ok_or_else(capacity_error)?;
    let mut sources = BudgetedScratch::try_allocate(ledger, len)?;
    for (index, &piece) in pieces.iter().enumerate() {
        observe(cancel)?;
        let b = match piece {
            RoutePiece::Line(path) => Bounds::line(path),
            RoutePiece::Arc(arc) => Bounds::circular(CircularSource::Arc(arc)),
            RoutePiece::Circle(path) => Bounds::circular(CircularSource::Traversal(path)),
        };
        sources.push(Source { index, bounds: [b.low[0], b.high[0], b.low[1], b.high[1]] })?;
    }
    for (index, target) in targets.iter().enumerate() {
        observe(cancel)?;
        let b = Bounds::support(target.support);
        let pad = i64::from(target.threshold_nm);
        let mut bounds = [0; 4];
        for axis in [0, 1] {
            bounds[2 * axis] = b.low[axis].checked_sub(pad).ok_or_else(capacity_error)?;
            bounds[2 * axis + 1] = b.high[axis].checked_add(pad).ok_or_else(capacity_error)?;
        }
        sources.push(Source { index, bounds })?;
    }
    Orders::from_sources(sources, pieces.len(), ledger, cancel)
}

fn check_source(source: Source, index: usize, support: ClearanceSupport, pad: i64) -> Result<()> {
    require(source.index == index)?;
    let [left, right, bottom, top] = source.bounds;
    let low = [left.checked_add(pad).ok_or_else(rejected)?, bottom.checked_add(pad).ok_or_else(rejected)?];
    let high = [right.checked_sub(pad).ok_or_else(rejected)?, top.checked_sub(pad).ok_or_else(rejected)?];
    verify_support_box(Bounds { low, high }, support)
}

fn check_sources(
    order: &Orders<'_>, pieces: &[RoutePiece], targets: &[ClearanceObstacle], cancel: CancellationToken<'_>,
) -> Result<()> {
    let (path, obstacles) = order.sources.as_slice().split_at_checked(order.split).ok_or_else(rejected)?;
    require(path.len() == pieces.len() && obstacles.len() == targets.len())?;
    for (i, (&source, &piece)) in path.iter().zip(pieces).enumerate() {
        observe(cancel)?;
        check_source(source, i, collect::support(piece), 0)?;
    }
    for (j, (&source, target)) in obstacles.iter().zip(targets).enumerate() {
        observe(cancel)?;
        check_source(source, j, target.support, i64::from(target.threshold_nm))?;
    }
    Ok(())
}

type Key = ((i64, usize), (i64, usize));

/// 严格键排除重报，扣减按较晚低端的独立计数。先核对两侧稠密号再还原原号。
fn account(
    [i, k]: [usize; 2], split: usize, sources: &[Source], expected: &mut [u64], previous: &mut Option<Key>,
) -> Result<[usize; 2]> {
    let j = k.checked_sub(split).ok_or_else(rejected)?;
    let a = sources.get(i).ok_or_else(rejected)?;
    let b = sources.get(k).ok_or_else(rejected)?;
    require(i < split && a.index == i && b.index == j)?;
    for axis in [0, 2] {
        require(a.bounds[axis] <= b.bounds[axis + 1] && b.bounds[axis] <= a.bounds[axis + 1])?;
    }
    let x = (a.bounds[0], i);
    let other = (b.bounds[0], k);
    let key = if x > other { (x, (b.bounds[2], k)) } else { (other, (a.bounds[2], i)) };
    require(previous.is_none_or(|old| old < key))?;
    let (_, late) = key.0;
    let slot = expected.get_mut(late).ok_or_else(rejected)?;
    *slot = slot.checked_sub(1).ok_or_else(rejected)?;
    *previous = Some(key);
    Ok([i, j])
}

/// 调用者已经按原几何核对左右稠密号、原号表、包含盒与每个低端的独立应有计数。
/// 逐对排除伪交和重复，最后核销遗漏。失败时须丢弃已经写入的临时行。
pub(in crate::segment_profile) fn walk(
    order: &mut Orders<'_>, expected: &mut [u64], cancel: CancellationToken<'_>,
    mut emit: impl FnMut([usize; 2]) -> Result<()>,
) -> Result<u64> {
    let split = order.split;
    let mut previous = None;
    let mut pairs = 0u64;
    order.visit_sources(cancel, |dense, sources| {
        let ids = account(dense, split, sources, expected, &mut previous)?;
        pairs = pairs.checked_add(1).ok_or_else(capacity_error)?;
        emit(ids)
    })?;
    for &left in expected.iter() {
        observe(cancel)?;
        require(left == 0)?;
    }
    Ok(pairs)
}

/// @brief 按异组闭盒交逐对提供原号。真实距离至多 s 时，逐轴距离均至多 s。
/// @pre 原路径和目标均已校验。每侧长度至多 u32::MAX。回调独占本次查询内的临时状态。
/// @post 仅在所有来源的预期数耗尽时返回对数。失败时调用方必须丢弃暂存结果。
/// @complexity L 个来源、B 对，扫描 O((L+B) log(L+1)) 时间，受控暂存 O(L)，不储存对表。
pub(super) fn visit(
    pieces: &[RoutePiece], targets: &[ClearanceObstacle], ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, emit: impl FnMut([usize; 2]) -> Result<()>,
) -> Result<u64> {
    if targets.is_empty() { return Ok(0); }
    let mut order = build(pieces, targets, ledger, cancel).map_err(cancel_at(ErrorStage::CandidateConstruction))?;
    let validate = cancel_at(ErrorStage::CandidateValidation);
    check_sources(&order, pieces, targets, cancel).map_err(validate)?;
    let mut expected = closed_counts::expected(&order, ledger, cancel).map_err(validate)?;
    walk(&mut order, expected.as_mut_slice(), cancel, emit).map_err(validate)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region_boolean::WORKING_SET_LIMIT;
    use cosmos_foundation::ErrorCode;
    use cosmos_pointset_checker::{Point, RawPoint32};

    #[test]
    fn source_mismatch_wrong_rank_and_unconsumed_counts_are_rejected() {
        let p = Point::try_from_i32(RawPoint32::new(1, 3)).unwrap();
        let pieces = [RoutePiece::Line([p; 2])];
        let targets = [ClearanceObstacle { support: ClearanceSupport::Point(p), threshold_nm: 1 }];
        let cancel = CancellationToken::empty();
        let ledger = ResourceLedger::new(0, 0, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        {
            let mut order = build(&pieces, &targets, &ledger, cancel).unwrap();
            let verify = |order: &Orders<'_>| check_sources(order, &pieces, &targets, cancel);
            verify(&order).unwrap();
            order.sources.as_mut_slice()[1].bounds[3] -= 1;
            assert_eq!(verify(&order).unwrap_err().code, ErrorCode::CandidateRejected);
            order.sources.as_mut_slice()[1].bounds[3] += 1;
            verify(&order).unwrap();
            let mut expected = closed_counts::expected(&order, &ledger, cancel).unwrap();
            assert_eq!(expected.as_slice(), [1, 0]);
            expected.as_mut_slice()[0] += 1;
            let error = walk(&mut order, expected.as_mut_slice(), cancel, |_| Ok(())).unwrap_err();
            assert_eq!(error.code, ErrorCode::CandidateRejected);
            order.y_ranks.as_mut_slice().swap(0, 1);
            let error = closed_counts::expected(&order, &ledger, cancel).err().unwrap();
            assert_eq!(error.code, ErrorCode::CandidateRejected);
        }
        ledger.seal().unwrap();
        assert_eq!(ledger.snapshot().used, 0);
    }

    #[test]
    fn the_same_count_cannot_cover_duplicate_wrong_side_or_disjoint_pairs() {
        let a = Source { index: 0, bounds: [0; 4] };
        let b = Source { index: 1, bounds: [0; 4] };
        let mut expected = [0, 0, 2];
        let mut previous = None;
        assert_eq!(account([0, 2], 2, &[a, b, a], &mut expected, &mut previous).unwrap(), [0, 0]);
        let reject = |ids, sources: &[Source]| {
            let mut remaining = expected;
            let mut key = previous;
            let error = account(ids, 2, sources, &mut remaining, &mut key).unwrap_err();
            assert_eq!(error.code, ErrorCode::CandidateRejected);
        };
        reject([0, 2], &[a, b, a]);
        reject([2, 0], &[a, b, a]);
        reject([1, 2], &[a, b, b]);
        reject([1, 2], &[a, b, Source { bounds: [0, 0, -2, -1], ..a }]);
        assert_eq!(account([1, 2], 2, &[a, b, a], &mut expected, &mut previous).unwrap(), [1, 0]);
        assert_eq!(expected, [0; 3]);
    }
}
