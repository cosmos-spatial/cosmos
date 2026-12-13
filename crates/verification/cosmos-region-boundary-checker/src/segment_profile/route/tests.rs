use super::{RouteDomain, RoutePiece, check, collect, entry};
use crate::region_boolean::WORKING_SET_LIMIT;
use crate::segment_profile::ClearanceObstacle;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_region_boundary::{ClearanceSupport, route_profile};
use cosmos_runtime::{LedgerState, ResourceLedger};

fn sample() -> ([RoutePiece; 3], ClearanceObstacle) {
    let [a, m, b] = [-6, 0, 6].map(|x| Point::try_from_i32(RawPoint32::new(x, 0)).unwrap());
    let paths = [[a, b], [b, a], [a, b]].map(RoutePiece::Line);
    (paths, ClearanceObstacle { support: ClearanceSupport::Point(m), threshold_nm: 0 })
}

#[test]
fn reject_same_root_with_wrong_piece_wrong_right_side_and_incomplete_coverage() {
    let (pieces, obstacle) = sample();
    let cancel = CancellationToken::empty();
    let ledger = ResourceLedger::new(0, 0, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    {
        let domain = RouteDomain::Travel;
        collect::validate(&pieces, domain, obstacle, cancel).unwrap();
        let rows = collect::collect(&pieces, obstacle, &ledger, cancel).unwrap();
        assert_eq!(rows.len(), 9);
        let frozen = route_profile::build(
            9, 7, false, |i| rows.get(i)?.input(), &ledger, cancel,
        ).unwrap();
        let check = |words: &[u64], n| check::frozen(&pieces, domain, &rows, words, n, cancel);
        let mut words = [0u64; 77];
        words.copy_from_slice(frozen.as_slice());
        check(&words, 7).unwrap();
        // 第 0、2 片同向重走同一段，两个中点仅有片号不同。
        assert_eq!(&words[12..22], &words[56..66]);
        words.swap(11, 55);
        let reject = |w: &[u64], n| {
            assert_eq!(check(w, n).unwrap_err().code, ErrorCode::CandidateRejected);
        };
        reject(&words, 7);
        for (index, bit) in [
            (22, 16), (22, 4), (23, 1), (66, 2u64 << 32), (0, 1u64 << 16),
        ] {
            words.copy_from_slice(frozen.as_slice());
            words[index] ^= bit;
            reject(&words, 7);
        }
        reject(&frozen.as_slice()[..66], 6);
    }
    ledger.seal().unwrap();
    assert_eq!(ledger.snapshot().used, 0);
}

#[test]
fn mixed_owner_budget_failure_and_commit_cancellation_leave_no_result() {
    let (pieces, target) = sample();
    let cancel = CancellationState::new();
    let borrowed = entry::borrowed(&pieces, cancel.token()).unwrap();
    assert_eq!(borrowed, (core::mem::size_of_val(&pieces) + cancel.token().borrowed_state_bytes()) as u64);
    let fixed = entry::controls(0).unwrap();
    let ledger = ResourceLedger::new(borrowed, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let error = entry::run(&pieces, RouteDomain::Travel, target, &ledger, cancel.token(), || {
        cancel.request_cancel();
    }).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    // 让最后一次峰值申请恰少一字节，前序已分配的数值字区或原行块也必须真实释放。
    let limit = ledger.snapshot().high_water - 1;
    let retry = CancellationState::new();
    let limited = ResourceLedger::new(borrowed, fixed, limit, limit).unwrap();
    let error = entry::run(&pieces, RouteDomain::Travel, target, &limited, retry.token(), || {
        panic!("预算不足时不得进入提交");
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    for snapshot in [limited.snapshot(), ledger.snapshot()] {
        assert_eq!(snapshot.state, LedgerState::Sealed);
        assert_eq!(snapshot.used, snapshot.exit);
        assert_eq!(snapshot.pending, 0);
    }
}
