use super::{WORKING_SET_LIMIT, borrowed_bytes, cost::control_bytes, run};
use crate::{event_merge_support::line, support_intersection::tests::publish};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_runtime::{LedgerState, ResourceLedger};

const TOKEN: CancellationToken<'_> = CancellationToken::empty();

#[test]
fn ordinary_support_release_is_joint_for_mixed_geometry_and_empty_operands() {
    let a = publish([line([0, 1, 0], [0, 0], [12, 0])]);
    let b = publish([
        line([0, 1, 0], [4, 0], [8, 0]),
        line([1, 0, -2], [2, -1], [2, 1]),
        line([1, 0, -4], [4, -1], [4, 1]),
        line([1, 0, -6], [6, -1], [6, 1]),
    ]);
    let empty = publish([]);
    let fixed = control_bytes().unwrap();
    for (inputs, (edge_count, isolated_count)) in [([&a, &b], (1, 1)), ([&a, &a], (1, 0)), ([&empty, &a], (0, 0))] {
        let borrowed = borrowed_bytes(inputs[0], inputs[1]).unwrap();
        let ledger = |limit| ResourceLedger::new(borrowed, fixed, limit, limit).unwrap();
        let success = ledger(WORKING_SET_LIMIT);
        let (curves, points) = run(inputs, &success, TOKEN, || {}).unwrap();
        assert_eq!((curves.edge_count(), points.point_count()), (edge_count, isolated_count));
        let finished = success.snapshot();
        assert_eq!((finished.state, finished.pending), (LedgerState::ClosedWithResult, 0));
        assert!(finished.used > fixed);
        let tight = ledger(finished.high_water - 1);
        assert_eq!(run(inputs, &tight, TOKEN, || panic!("超额不可提交")).err().unwrap().code, ErrorCode::BudgetExceeded);

        let cancel = CancellationState::new();
        let cancelled = ledger(WORKING_SET_LIMIT);
        let error = run(inputs, &cancelled, cancel.token(), || {
            let prepared = cancelled.snapshot();
            assert_eq!((prepared.state, prepared.used, prepared.pending), (LedgerState::Open, finished.used, 0));
            cancel.request_cancel();
        }).err().unwrap();
        assert_eq!(error.code, ErrorCode::Cancelled);
        for failed in [&tight, &cancelled] {
            let end = failed.snapshot();
            assert_eq!((end.state, end.used, end.pending, end.borrowed), (LedgerState::Sealed, fixed, 0, borrowed));
        }
    }
}
