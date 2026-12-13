//! 非空目标组的最小净距裕量。临时计数与排序在冻结原路径之前归还。

use super::{RouteClearanceProfile, RouteDomain, RouteMarginProfile, RoutePiece, entry, hits, margin_check};
use super::margin_events::{self, Event, Piece, Table};
use crate::error::{capacity_error, observe_at};
use crate::region_boolean::WORKING_SET_LIMIT;
use crate::segment_profile::{ClearanceMapCost, ClearanceObstacle, blocks::Rows};
use core::mem::{size_of, size_of_val};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_region_boundary::route_margin::{Counts, Ends};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// @brief 保留非空组的全部内部切点和原接头，按真实原序比较最小裕量与零。
/// @pre 调用者计入门面控制，原片和目标只读借用到结果释放。
/// @post 不给出最小来源或裕量数值。任一阶段失败、取消或空目标组均无交付。
/// @complexity L 个来源、B 个闭盒交对、J 个内部出现，时间 O((L+B) log(L+1)+J log(J+1))，
/// 临时存储 O(L+J) 加同步独占的数值字区，结果按实际不同组数计量。
pub fn publish_route_margin_profile<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, targets: &'a [ClearanceObstacle],
    cancel: CancellationToken<'_>, outer: u64,
) -> Result<RouteMarginProfile<'a>> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let memory = hits::borrowed(pieces, targets, cancel)?;
    let ledger = ResourceLedger::new(memory, controls(outer)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    run(pieces, domain, targets, &ledger, cancel, || {})
}

pub(super) fn controls(outer: u64) -> Result<u64> {
    // 复用原路径和闭盒核销控制，另计内部出现块、排序、原片状态及两套三态证据。
    let local = size_of::<(
        [Result<Table<'_>>; 5], [Result<Rows<'_, Event>>; 4],
        [Result<BudgetedScratch<'_, Piece>>; 5], [Result<BudgetedScratch<'_, usize>>; 6],
        [Result<BudgetedScratch<'_, Event>>; 5], [Result<RouteMarginProfile<'_>>; 8],
        [Piece; 12], [Event; 28], [Counts; 16], [Ends; 8], [RoutePiece; 12],
        [Error; 20], [CancellationToken<'_>; 24], [usize; 180], [i64; 100],
    )>() as u64;
    hits::controls(outer)?.checked_add(local).ok_or_else(capacity_error)
}

fn run<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, targets: &'a [ClearanceObstacle],
    ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<RouteMarginProfile<'a>> {
    let result = (|| {
        hits::validate(pieces, domain, targets, cancel)?;
        if targets.is_empty() {
            return Err(Error { stage: Some(ErrorStage::InputValidation), ..Error::new(ErrorCode::ContractMismatch) });
        }
        observe_at(cancel, ErrorStage::ResourceAdmission)?;
        let rows = {
            let mut table = margin_events::collect_events(pieces, targets, ledger, cancel)?;
            let ids = table.order(ledger, cancel)?;
            let n = u32::try_from(targets.len()).map_err(|_| capacity_error())?;
            margin_check::reduce(&mut table, ids.as_slice(), n, ledger, cancel)?
        };
        let (len, prepared) = entry::freeze(pieces, domain, rows, ledger, cancel)?;
        let snapshot = ledger.snapshot();
        let cost = ClearanceMapCost {
            borrowed_bytes: snapshot.borrowed,
            peak_controlled_bytes: snapshot.high_water,
            result_allocation_bytes: prepared.allocation_bytes(),
        };
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let words = prepared.finish_for_return().map_err(|(error, _)| error)?;
        Ok(RouteClearanceProfile {
            pieces, domain, source: targets, borrowed_target_bytes: size_of_val(targets), len, words, cost,
        })
    })();
    if result.is_err() { ledger.seal()?; }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::{ClearanceCondition, ClearanceSupport, route::query};
    use core::cmp::Ordering::Equal;
    use cosmos_foundation::CancellationState;
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_runtime::LedgerState;

    fn sample() -> ([RoutePiece; 1], [ClearanceObstacle; 3]) {
        let p = |x| Point::try_from_i32(RawPoint32::new(x, 0)).unwrap();
        let pieces = [RoutePiece::Line([p(0), p(10)])];
        let targets = [(2, 3), (9, 4), (5, 1)].map(|(x, threshold_nm)| {
            ClearanceObstacle { support: ClearanceSupport::Point(p(x)), threshold_nm }
        });
        (pieces, targets)
    }

    #[test]
    fn masked_changes_cannot_be_deleted_duplicated_or_reordered() {
        let (pieces, targets) = sample();
        let token = CancellationToken::empty();
        let ledger = ResourceLedger::new(0, 0, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        {
            let mut table = margin_events::collect_events(&pieces, &targets, &ledger, token).unwrap();
            let ids = table.order(&ledger, token).unwrap();
            let [a, b, c, d]: [usize; 4] = ids.as_slice().try_into().unwrap();
            let check = |t: &mut Table<'_>, input: &[usize]| {
                margin_check::reduce(t, input, 3, &ledger, token).map(|rows| rows.len())
            };
            // 两个 x=5 事件已被第三项遮蔽，最小裕量处处为负。
            assert_eq!(check(&mut table, &[a, b, c, d]).unwrap(), 5);
            for input in [&[a, b, d][..], &[a, b, b, d], &[a, c, b, d], &[a, d, b, c], &[usize::MAX, b, c, d]] {
                assert_eq!(check(&mut table, input).unwrap_err().code, ErrorCode::CandidateRejected);
            }
            let old = table.pieces.as_slice()[0];
            table.pieces.as_mut_slice()[0].end = Equal;
            assert_eq!(check(&mut table, ids.as_slice()).unwrap_err().code, ErrorCode::CandidateRejected);
            table.pieces.as_mut_slice()[0] = old;
            table.pieces.as_mut_slice()[0].last[1] += 1;
            assert_eq!(check(&mut table, ids.as_slice()).unwrap_err().code, ErrorCode::CandidateRejected);
        }
        ledger.seal().unwrap();
        assert_eq!(ledger.snapshot().used, 0);
    }

    #[test]
    fn targets_are_still_charged_when_the_group_is_located_or_solved() {
        let (pieces, targets) = sample();
        let token = CancellationState::new();
        let profile = publish_route_margin_profile(&pieces, RouteDomain::Travel, &targets, token.token(), 0).unwrap();
        let inputs = size_of_val(&pieces) + size_of_val(&targets);
        assert_eq!(profile.cost().borrowed_bytes, (inputs + token.token().borrowed_state_bytes()) as u64);
        let idle = query::borrowed(&profile, CancellationToken::empty()).unwrap();
        assert_eq!(idle, profile.cost().result_allocation_bytes + (size_of_val(&profile) + inputs) as u64);
        assert_eq!(query::borrowed(&profile, token.token()).unwrap(), idle + token.token().borrowed_state_bytes() as u64);
        let set = profile.feasible(ClearanceCondition::AtLeast).unwrap();
        let pos = profile.get(1).unwrap().position();
        token.request_cancel();
        for e in [
            profile.locate_with_cancel(pos, token.token()).err().unwrap(),
            set.locate_with_cancel(pos, token.token()).err().unwrap(),
            profile.feasible_with_cancel(ClearanceCondition::Equal, token.token()).err().unwrap(),
        ] {
            assert_eq!(e.code, ErrorCode::Cancelled);
        }
    }

    #[test]
    fn peak_shortfall_and_late_cancel_reclaim_all_event_blocks() {
        let (pieces, targets) = sample();
        let token = CancellationState::new();
        let bytes = hits::borrowed(&pieces, &targets, token.token()).unwrap();
        let fixed = controls(0).unwrap();
        let ledger = ResourceLedger::new(bytes, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        let e = run(&pieces, RouteDomain::Travel, &targets, &ledger, token.token(),
            || { token.request_cancel(); }).err().unwrap();
        assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        let limit = ledger.snapshot().high_water - 1;
        let limited = ResourceLedger::new(bytes, fixed, limit, limit).unwrap();
        let retry = CancellationState::new();
        let e = run(&pieces, RouteDomain::Travel, &targets, &limited, retry.token(),
            || panic!("预算不足不得提交")).err().unwrap();
        assert_eq!(e.code, ErrorCode::BudgetExceeded);
        for snapshot in [limited.snapshot(), ledger.snapshot()] {
            assert_eq!(snapshot.state, LedgerState::Sealed);
            assert_eq!(snapshot.used, snapshot.exit);
            assert_eq!(snapshot.pending, 0);
        }
    }
}
