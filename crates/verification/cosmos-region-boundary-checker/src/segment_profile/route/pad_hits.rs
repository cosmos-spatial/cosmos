//! 等宽圆端走线与一组圆焊盘及异宽目标共用的闭盒映射、全程筛查与交付。

use super::{RouteClearanceHits, RouteDomain, RoutePadClearanceHits, RoutePadTarget, RoutePiece, collect, entry, hit_boxes, hits, round_hits};
use crate::error::{capacity_error, observe_at, rejected, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use crate::segment_profile::{ClearanceObstacle, ClearanceSupport, RoundClearanceTarget, map::{distance, feet}};
use core::mem::{size_of, size_of_val};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_runtime::{BudgetedScratch, PreparedResult, ResourceLedger};

/// @brief 绑定完整原路径与原焊盘。两份借用在结果存续期间保持有效。
/// @pre 同坐标系，外层按值控制已计入 outer。输入范围和片接续由本次调用验证。
/// @post 按原号交付每个真实命中及该类别的最小片号。失败不发布。
/// @complexity 仅对实际闭盒对执行精确比较。线性受控暂存和一次独占距离字区。
pub fn publish_route_pad_clearance_hits<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, width_nm: u32, targets: &'a [RoutePadTarget],
    cancel: CancellationToken<'_>, outer: u64,
) -> Result<RoutePadClearanceHits<'a>> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = ledger_for(pieces, targets, outer, cancel)?;
    run(pieces, domain, width_nm, targets, &ledger, cancel, || {})
}

// 两种输入都直接从原切片按值读取。仅此模块允许把圆焊盘解释为点支撑。
pub(super) trait Target: Copy {
    fn original(self) -> RoundClearanceTarget;
}

impl Target for RoutePadTarget {
    fn original(self) -> RoundClearanceTarget {
        RoundClearanceTarget {
            support: ClearanceSupport::Point(self.center),
            diameter_nm: self.diameter_nm, threshold_nm: self.threshold_nm,
        }
    }
}

impl Target for RoundClearanceTarget {
    fn original(self) -> RoundClearanceTarget { self }
}

pub(super) fn ledger_for<T: Target>(
    pieces: &[RoutePiece], targets: &[T], outer: u64, cancel: CancellationToken<'_>,
) -> Result<ResourceLedger> {
    let bytes = u64::try_from(size_of_val(targets)).map_err(|_| capacity_error())?;
    let borrowed = entry::borrowed(pieces, cancel)?.checked_add(bytes).ok_or_else(capacity_error)?;
    let local = size_of::<(
        [Result<BudgetedScratch<'_, ClearanceObstacle>>; 5], [Result<BudgetedScratch<'_, u32>>; 6],
        [Result<RouteClearanceHits<'_, T, u32>>; 8], [T; 12], [RoundClearanceTarget; 12], [round_hits::Scratch<'_, '_>; 4], [RoutePiece; 8],
        [ClearanceObstacle; 8], [ClearanceSupport; 12], [Error; 16], [CancellationToken<'_>; 12],
        [usize; 96], [i128; 40], [u64; 40], [u32; 16],
    )>() as u64;
    let control = [hits::controls(outer)?, local, feet::controls(), distance::controls()]
        .into_iter().try_fold(0, |a, b| u64::checked_add(a, b).ok_or_else(capacity_error))?;
    ResourceLedger::new(borrowed, control, WORKING_SET_LIMIT, WORKING_SET_LIMIT)
}

pub(super) fn run<'a, T: Target>(
    pieces: &'a [RoutePiece], domain: RouteDomain, width: u32, targets: &'a [T],
    ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<RouteClearanceHits<'a, T, u32>> {
    let candidate = prepare(pieces, domain, width, targets, ledger, cancel);
    hits::deliver(pieces, domain, (width, targets), ledger, candidate, cancel, before_commit)
}

fn prepare<'l, T: Target>(
    pieces: &[RoutePiece], domain: RouteDomain, width: u32, targets: &[T],
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<(u64, PreparedResult<'l, u64>)> {
    collect::validate_path(pieces, domain, cancel)?;
    u32::try_from(targets.len()).map_err(|_| capacity_error())?;
    let mut count = 0usize;
    for (i, item) in targets.iter().enumerate() {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let target = item.original();
        target.support.validate().map_err(|e| Error { input_index: Some(i as u64), ..e })?;
        if width > 0 && target.diameter_nm > 0 {
            count = count.checked_add(1).ok_or_else(capacity_error)?;
        }
    }
    if count == 0 { return hits::aggregate(0, ledger, cancel, |_, _| Ok(0)); }
    hits::aggregate(targets.len(), ledger, cancel, |best, expected| {
        let mut boxes = BudgetedScratch::try_allocate(ledger, count)?;
        let mut ids = BudgetedScratch::try_allocate(ledger, count)?;
        for (j, &target) in targets.iter().enumerate() {
            observe_at(cancel, ErrorStage::CandidateConstruction)?;
            if target.original().diameter_nm == 0 { continue; }
            boxes.push(envelope(width, target))?;
            ids.push(u32::try_from(j).map_err(|_| capacity_error())?)?;
        }
        verify_map(width, targets, boxes.as_slice(), ids.as_slice(), cancel)?;
        let mut work = round_hits::Scratch::new(ledger, cancel);
        hit_boxes::visit(pieces, boxes.as_slice(), ledger, cancel, |[i, k]| {
            let j = *ids.as_slice().get(k).ok_or_else(rejected)? as usize;
            let target = *targets.get(j).ok_or_else(rejected)?;
            let piece = *pieces.get(i).ok_or_else(rejected)?;
            let id = u32::try_from(i).map_err(|_| capacity_error())?;
            let value = work.compare(piece, width, target.original())?;
            // 一个闭片对同一阈值只需最小距离的三态，可直接作为该片的最小类别。
            best.get_mut(j).ok_or_else(rejected)?.include(id, core::iter::once((value, None)));
            expected.get_mut(j).ok_or_else(rejected)?.record(id, value, None);
            Ok(())
        })
    })
}

// 原片和目标各含一个整纳米输入点，两点距离至多 2√2×10⁹ nm。
// 该上界只用于建盒。向上取整与截断不会参与最终距离比较。
const CAP: u32 = 3_000_000_000;

fn envelope(width: u32, input: impl Target) -> ClearanceObstacle {
    let target = input.original();
    let sum = u128::from(width) + u128::from(target.diameter_nm);
    let expansion = sum.div_ceil(2) + u128::from(target.threshold_nm);
    ClearanceObstacle {
        support: target.support,
        threshold_nm: expansion.min(u128::from(CAP)) as u32,
    }
}

/// 按原输入逐个检查紧凑表。正直径的出现恰占一项，扩张量须为截断后最小的整数上界。
fn verify_map<T: Target>(
    width: u32, targets: &[T], boxes: &[ClearanceObstacle], ids: &[u32],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    require(width > 0 && boxes.len() == ids.len())?;
    let mut k = 0;
    for (j, item) in targets.iter().enumerate() {
        let target = item.original();
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        if target.diameter_nm == 0 { continue; }
        let item = boxes.get(k).ok_or_else(rejected)?;
        require(ids.get(k).copied().map(|i| i as usize) == Some(j))?;
        require(same_support(item.support, target.support))?;
        let h = 2 * u128::from(target.threshold_nm) + u128::from(target.diameter_nm) + u128::from(width);
        let needed = h.min(2 * u128::from(CAP));
        let twice = 2 * u128::from(item.threshold_nm);
        require(needed <= twice && twice < needed + 2)?;
        k += 1;
    }
    require(k == boxes.len())
}

// 这里核对原输入身份。弧方向或圆上点被改动，即使外包相同也不得复用。
fn same_support(a: ClearanceSupport, b: ClearanceSupport) -> bool {
    use ClearanceSupport::{Circle, Fragment, Point};
    use cosmos_support_checker::DirectedFragment::{Arc, Segment};
    match (a, b) {
        (Point(a), Point(b)) => a == b,
        (Circle { center: a, through: p }, Circle { center: b, through: q }) => a == b && p == q,
        (Fragment(Segment { start: a, end: b }), Fragment(Segment { start: c, end: d })) =>
            a == c && b == d,
        (Fragment(Arc { start: a, end: b, center: p, direction: u }),
         Fragment(Arc { start: c, end: d, center: q, direction: v })) =>
            a == c && b == d && p == q && core::mem::discriminant(&u) == core::mem::discriminant(&v),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_runtime::LedgerState;

    fn p(x: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, 0)).unwrap() }

    #[test]
    fn compact_coverage_requires_the_exact_center_origin_and_outward_limit() {
        let pads = [
            RoutePadTarget { center: p(1), diameter_nm: 2, threshold_nm: 1 },
            RoutePadTarget { center: p(2), diameter_nm: 0, threshold_nm: 1 },
            RoutePadTarget { center: p(3), diameter_nm: 4, threshold_nm: u64::MAX },
        ];
        let cancel = CancellationToken::empty();
        let a = envelope(3, pads[0]);
        let b = envelope(3, pads[2]);
        assert_eq!((a.threshold_nm, b.threshold_nm), (4, CAP));
        let check = |boxes: &[ClearanceObstacle], ids: &[u32]| verify_map(3, &pads, boxes, ids, cancel);
        check(&[a, b], &[0, 2]).unwrap();
        for ids in [[0, 1], [2, 0], [0, 0]] {
            assert_eq!(check(&[a, b], &ids).unwrap_err().code, ErrorCode::CandidateRejected);
        }
        for bad in [
            ClearanceObstacle { threshold_nm: 3, ..a }, ClearanceObstacle { threshold_nm: 5, ..a },
            ClearanceObstacle { support: b.support, ..a },
        ] {
            assert_eq!(check(&[bad, b], &[0, 2]).unwrap_err().code, ErrorCode::CandidateRejected);
        }
        assert_eq!(check(&[a], &[0]).unwrap_err().code, ErrorCode::CandidateRejected);
    }

    #[test]
    fn a_changed_support_with_identical_bounds_must_not_pass() {
        use cosmos_intersection::ArcDirection::{Clockwise, Counterclockwise};
        use cosmos_support_checker::DirectedFragment::Arc;
        let arc = |direction| ClearanceSupport::Fragment(Arc {
            start: [0, -4], end: [0, 4], center: [0, 0], direction,
        });
        let targets = [RoundClearanceTarget { support: arc(Clockwise), diameter_nm: 1, threshold_nm: 2 }];
        let mut item = envelope(2, targets[0]);
        item.support = arc(Counterclockwise);
        let error = verify_map(2, &targets, &[item], &[0], CancellationToken::empty()).unwrap_err();
        assert_eq!(error.code, ErrorCode::CandidateRejected);
    }

    #[test]
    fn mixed_distance_areas_are_released_on_budget_and_commit_failure() {
        use cosmos_intersection::ArcDirection::Clockwise;
        use cosmos_region_boundary::arc_profile::CircleTraversal;
        let pieces = [
            RoutePiece::Line([p(-4), p(5)]),
            RoutePiece::Circle(CircleTraversal { center: p(0), start: p(5), direction: Clockwise }),
        ];
        // 直段的盒恰与目标盒相接，必须核对零距事件。整周最近射线 (6,1) 的参数含根。
        let at = |x| Point::try_from_i32(RawPoint32::new(x, 1)).unwrap();
        let targets = [RoundClearanceTarget {
            support: ClearanceSupport::Circle { center: at(6), through: at(7) },
            diameter_nm: 3, threshold_nm: 1,
        }];
        let state = CancellationState::new();
        let token = state.token();
        let outer = round_hits::controls(0).unwrap();
        let ledger = ledger_for(&pieces, &targets, outer, token).unwrap();
        let e = run(&pieces, RouteDomain::Travel, 3, &targets, &ledger, token, || state.request_cancel())
            .err().unwrap();
        assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        let snapshot = ledger.snapshot();
        assert_eq!(snapshot.borrowed, (size_of_val(&targets) + size_of_val(&pieces) + token.borrowed_state_bytes()) as u64);
        use cosmos_region_boundary::{foot_coordinate, segment_profile};
        let live_words = segment_profile::Exact::words().unwrap()
            + foot_coordinate::circular_distance_words().unwrap()
            + foot_coordinate::distance_words().unwrap();
        assert!(snapshot.high_water >= snapshot.borrowed + snapshot.exit + 4 * live_words as u64);
        let limit = snapshot.high_water - 1;
        let limited = ResourceLedger::new(snapshot.borrowed, snapshot.exit, limit, limit).unwrap();
        let next = CancellationState::new();
        let e = run(&pieces, RouteDomain::Travel, 3, &targets, &limited, next.token(), || panic!("禁止提交"))
            .err().unwrap();
        assert_eq!(e.code, ErrorCode::BudgetExceeded);
        for s in [snapshot, limited.snapshot()] {
            assert_eq!((s.state, s.used, s.pending), (LedgerState::Sealed, s.exit, 0));
        }
    }

    #[test]
    fn a_failed_batch_releases_the_scan_tables_and_cannot_publish_a_prefix() {
        let pieces = [RoutePiece::Line([p(-3), p(3)])];
        let pads = [RoutePadTarget { center: p(0), diameter_nm: 2, threshold_nm: 0 }; 4];
        let state = CancellationState::new();
        let token = state.token();
        let ledger = ledger_for(&pieces, &pads, 0, token).unwrap();
        let err = run(&pieces, RouteDomain::Travel, 3, &pads, &ledger, token, || state.request_cancel())
            .err().unwrap();
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        let snapshot = ledger.snapshot();
        assert_eq!(snapshot.borrowed, (size_of_val(&pads) + size_of_val(&pieces) + token.borrowed_state_bytes()) as u64);
        let limit = snapshot.high_water - 1;
        let limited = ResourceLedger::new(snapshot.borrowed, snapshot.exit, limit, limit).unwrap();
        let other = CancellationState::new();
        let err = run(&pieces, RouteDomain::Travel, 3, &pads, &limited, other.token(), || panic!("预算不足"))
            .err().unwrap();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        for b in [snapshot, limited.snapshot()] {
            assert_eq!((b.state, b.used, b.pending), (LedgerState::Sealed, b.exit, 0));
        }
    }
}
