//! 对每个异组候选只运行一次已验的单片查询，在同一账目内归并，再核对冻结结果。

use super::{RouteClearanceHit, RouteClearanceHits, RouteDomain, RoutePiece, collect, entry, hit_boxes, hit_check};
use super::hit_check::Expected;
use crate::closed_boxes::{Orders, Source};
use crate::error::{cancel_at, capacity_error, observe_at, rejected};
use crate::region_boolean::WORKING_SET_LIMIT;
use crate::segment_profile::{ClearanceMapCost, ClearanceObstacle};
use core::mem::{size_of, size_of_val};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_region_boundary::route_hits::{self, Best};
use cosmos_runtime::{BudgetedScratch, PreparedResult, ResourceLedger};

/// @brief 将全路径上的阈值命中按原目标号交付，首次出现的片号按输入顺序取最小。
/// @pre 两个输入只读，存活到结果释放。outer 包含调用者的按值控制。
/// @post 状态、见证及遗漏均已核对。失败或提交前取消无部分结果。
/// @complexity L 个来源、B 个闭盒对和 J 个局部切点，时间 O((L+B) log(L+1)+J)，
/// 受控暂存 O(L) 加一份按需数值字区。同步独占，无常驻索引。
pub fn publish_route_clearance_hits<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, targets: &'a [ClearanceObstacle],
    cancel: CancellationToken<'_>, outer: u64,
) -> Result<RouteClearanceHits<'a>> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let memory = borrowed(pieces, targets, cancel)?;
    let ledger = ResourceLedger::new(memory, controls(outer)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    run(pieces, domain, targets, &ledger, cancel, || {})
}

pub(super) fn borrowed(
    pieces: &[RoutePiece], targets: &[ClearanceObstacle], cancel: CancellationToken<'_>,
) -> Result<u64> {
    entry::borrowed(pieces, cancel)?
        .checked_add(u64::try_from(size_of_val(targets)).map_err(|_| capacity_error())?)
        .ok_or_else(capacity_error)
}

pub(super) fn validate(
    pieces: &[RoutePiece], domain: RouteDomain, targets: &[ClearanceObstacle], cancel: CancellationToken<'_>,
) -> Result<()> {
    collect::validate_path(pieces, domain, cancel)?;
    u32::try_from(targets.len()).map_err(|_| capacity_error())?;
    for (j, target) in targets.iter().enumerate() {
        observe_at(cancel, ErrorStage::InputValidation)?;
        target.support.validate().map_err(|e| Error { input_index: Some(j as u64), ..e })?;
    }
    Ok(())
}

pub(super) fn controls(outer: u64) -> Result<u64> {
    // 原路径控制已含直线和圆路径两类局部查询、字区、冻结与共享交付。
    // 补计两轴建序、树遍历、独立计数、目标归并和回调仍持有的外层对象。
    let local = size_of::<(
        [Result<Orders<'_>>; 6], [Result<BudgetedScratch<'_, Source>>; 5],
        [Result<BudgetedScratch<'_, usize>>; 10], [Result<BudgetedScratch<'_, [u32; 4]>>; 4],
        [Result<BudgetedScratch<'_, u64>>; 5], [Result<BudgetedScratch<'_, Best>>; 5],
        [Result<BudgetedScratch<'_, Expected>>; 5], [Result<RouteClearanceHits<'_>>; 8],
        [RouteClearanceHit; 8], [Source; 20], [&[ClearanceObstacle]; 16], [ClearanceObstacle; 12],
        [Best; 12], [Expected; 12], [usize; 224], [i64; 96], [CancellationToken<'_>; 20], [Error; 20],
    )>() as u64;
    entry::controls(outer)?.checked_add(local).ok_or_else(capacity_error)
}

fn run<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, targets: &'a [ClearanceObstacle],
    ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<RouteClearanceHits<'a>> {
    let candidate = prepare(pieces, domain, targets, ledger, cancel);
    deliver(pieces, domain, ((), targets), ledger, candidate, cancel, before_commit)
}

/// 原输入只在检查通过后与冻结表一起交付。取消发生在移交前时，不转出结果所有权。
pub(super) fn deliver<'a, T, W>(
    pieces: &'a [RoutePiece], domain: RouteDomain, (width, targets): (W, &'a [T]), ledger: &ResourceLedger,
    candidate: Result<(u64, PreparedResult<'_, u64>)>, cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<RouteClearanceHits<'a, T, W>> {
    let result = candidate.and_then(|(pairs, prepared)| {
        let snapshot = ledger.snapshot();
        let cost = ClearanceMapCost {
            borrowed_bytes: snapshot.borrowed,
            peak_controlled_bytes: snapshot.high_water,
            result_allocation_bytes: prepared.allocation_bytes(),
        };
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let words = prepared.finish_for_return().map_err(|(error, _)| error)?;
        Ok(RouteClearanceHits { pieces, domain, targets, width, words, pairs, cost })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    pieces: &[RoutePiece], domain: RouteDomain, targets: &[ClearanceObstacle],
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<(u64, PreparedResult<'l, u64>)> {
    validate(pieces, domain, targets, cancel)?;
    aggregate(targets.len(), ledger, cancel, |best, expected| {
        let mut owner = None;
        let construct = cancel_at(ErrorStage::CandidateConstruction);
        let pairs = hit_boxes::visit(pieces, targets, ledger, cancel, |[i, j]| {
            observe_at(cancel, ErrorStage::CandidateConstruction)?;
            let id = u32::try_from(i).map_err(|_| capacity_error())?;
            let piece = *pieces.get(i).ok_or_else(rejected)?;
            let target = *targets.get(j).ok_or_else(rejected)?;
            let mut slots = (
                best.get_mut(j).ok_or_else(rejected)?,
                expected.get_mut(j).ok_or_else(rejected)?,
            );
            collect::with_profile(piece, target, &mut owner, ledger, cancel, &mut slots,
                |(candidate, witness), knots| {
                    candidate.include(id, knots.iter().map(|k| (k.at(), k.after())));
                    for k in knots { witness.record(id, k.at(), k.after()); }
                    Ok(())
                },
                |(candidate, witness), knots| {
                    candidate.include(id, knots.iter().map(|k| (k.at(), k.after())));
                    for k in knots { witness.record(id, k.at(), k.after()); }
                    Ok(())
                },
            ).map_err(construct)
        })?;
        Ok(pairs)
    })
}

/// 按本次原目标数建立候选与检查槽。扫描回调结束后先归还其私有暂存，再冻结并逐号核对。
pub(super) fn aggregate<'l>(
    count: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    scan: impl FnOnce(&mut [Best], &mut [Expected]) -> Result<u64>,
) -> Result<(u64, PreparedResult<'l, u64>)> {
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let mut best = BudgetedScratch::try_allocate(ledger, count)?;
    let mut expected = BudgetedScratch::try_allocate(ledger, count)?;
    for _ in 0..count {
        observe_at(cancel, ErrorStage::CandidateConstruction)?;
        best.push(Best::EMPTY)?;
        expected.push(Expected::default())?;
    }
    let pairs = scan(best.as_mut_slice(), expected.as_mut_slice())?;
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    observe_at(cancel, ErrorStage::CandidateConstruction)?;
    let frozen = route_hits::freeze(best.as_slice(), ledger, cancel).map_err(construct)?;
    drop(best);
    hit_check::frozen(expected.as_slice(), frozen.as_slice(), cancel)?;
    drop(expected);
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let prepared = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
    Ok((pairs, prepared))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::ClearanceSupport;
    use core::cmp::Ordering::{Equal, Greater, Less};
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_runtime::LedgerState;

    #[test]
    fn frozen_words_must_match_every_expected_origin_relation_and_length() {
        let mut expected = [Expected::default(); 3];
        expected[1].record(1, Equal, Some(Greater));
        expected[1].record(4, Equal, Some(Less));
        expected[1].record(2, Greater, Some(Less));
        expected[2].record(3, Equal, None);
        let check = |words: &[u64]| hit_check::frozen(&expected, words, CancellationToken::empty());
        let a = (1u64 << 32) | 2;
        let b = (2u64 << 32) | 3;
        check(&[a, 0, b, 1]).unwrap();
        for words in [
            &[a, 0][..], &[a, 1, b, 1], &[a + 2, 0, b, 1], &[2, 0, b, 1], &[b, 1, a, 0],
            &[a, 0, b, 2], &[a, 0, b, 1, 3], &[a, 0, b, 1, b, 1],
        ] {
            assert_eq!(check(words).unwrap_err().code, ErrorCode::CandidateRejected);
        }
    }

    #[test]
    fn exact_pair_failure_and_commit_cancellation_leave_no_live_allocation() {
        let [a, m, b] = [-6, 0, 6].map(|x| Point::try_from_i32(RawPoint32::new(x, 0)).unwrap());
        let pieces = [[a, b], [b, a]].map(RoutePiece::Line);
        let targets = [ClearanceObstacle { support: ClearanceSupport::Point(m), threshold_nm: 3 }; 3];
        let cancel = CancellationState::new();
        let borrowed = entry::borrowed(&pieces, cancel.token()).unwrap() + size_of_val(&targets) as u64;
        let fixed = controls(0).unwrap();
        let ledger = ResourceLedger::new(borrowed, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        let error = run(&pieces, RouteDomain::Loop, &targets, &ledger, cancel.token(),
            || { cancel.request_cancel(); }).err().unwrap();
        assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        let limit = ledger.snapshot().high_water - 1;
        let limited = ResourceLedger::new(borrowed, fixed, limit, limit).unwrap();
        let retry = CancellationState::new();
        let error = run(&pieces, RouteDomain::Loop, &targets, &limited, retry.token(),
            || panic!("预算不足不得提交")).err().unwrap();
        assert_eq!(error.code, ErrorCode::BudgetExceeded);
        for snapshot in [limited.snapshot(), ledger.snapshot()] {
            assert_eq!(snapshot.state, LedgerState::Sealed);
            assert_eq!(snapshot.used, snapshot.exit);
            assert_eq!(snapshot.pending, 0);
        }
    }
}
