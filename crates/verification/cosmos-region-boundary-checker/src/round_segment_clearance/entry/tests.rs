use super::*;
use cosmos_foundation::CancellationState;
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_runtime::LedgerState;

fn disk(x: i32, y: i32, diameter_nm: u32) -> RoundSegment {
    let p = Point::try_from_i32(RawPoint32::new(x, y)).unwrap();
    RoundSegment { center: [p; 2], diameter_nm }
}

fn budget(query: Query<'_>, available: u64) -> ResourceLedger {
    let borrowed = borrowed_bytes(query.input).unwrap();
    let fixed = control(0).unwrap();
    let limit = borrowed + fixed + available;
    ResourceLedger::new(borrowed, fixed, limit, limit).unwrap()
}

#[test]
fn round_segment_clearance_dense_budget_and_final_cancel_return_all_scratch() {
    let both = [disk(0, 0, 3); 64];
    let query = Query { input: [&both, &both], threshold: 0 };
    let limited = budget(query, 29_000);
    let error = run(query, &limited, CancellationToken::empty(), || panic!("超预算不得进入提交")).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::BudgetExceeded, Some(ErrorStage::ResourceAdmission)));
    assert_eq!(limited.snapshot().state, LedgerState::Sealed);
    assert_eq!(limited.snapshot().used, limited.snapshot().exit);
    assert_eq!(limited.snapshot().pending, 0);

    let left = [disk(0, 0, 3); 33];
    let right = [disk(3, 0, 3); 33];
    let query = Query { input: [&left, &right], threshold: 0 };
    let ledger = budget(query, 1_000_000);
    let cancel = CancellationState::new();
    let error = run(query, &ledger, cancel.token(), || {
        let shared = SharedControlLayout::<u64>::for_type().unwrap().allocation_bytes();
        let now = ledger.snapshot();
        assert_eq!(now.used - now.exit, 1089 * ROW_BYTES + shared);
        cancel.request_cancel();
    }).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    assert_eq!(ledger.snapshot().state, LedgerState::Sealed);
    assert_eq!(ledger.snapshot().used, ledger.snapshot().exit);
    assert_eq!(ledger.snapshot().pending, 0);
}

#[test]
fn round_segment_clearance_checker_detects_missing_candidate_and_wrong_frozen_rows() {
    let left = [disk(0, 0, 3); 33];
    let right = [disk(3, 0, 3); 33];
    let query = Query { input: [&left, &right], threshold: 0 };
    let cancel = CancellationToken::empty();
    let ledger = budget(query, 1_000_000);
    let mut orders = Orders::build(query, &ledger, cancel).unwrap().unwrap();
    let mut expected = count::expected(query, &orders, &ledger, cancel).unwrap();
    expected.as_mut_slice()[33] += 1;
    let error = check::real_count(query, Some(&mut orders), expected.as_mut_slice(), 2000, cancel).unwrap_err();
    assert_eq!(error.code, ErrorCode::CandidateRejected);

    let query = Query { input: [&left[..1], &right[..2]], threshold: 0 };
    let valid = [0, 1, 1, 1];
    check::frozen(query, &valid, 2, cancel).unwrap();
    for wrong in [[0, 1, 0, 1], [0, 0, 1, 1], [0, 1, 2, 1]] {
        assert_eq!(check::frozen(query, &wrong, 2, cancel).unwrap_err().code, ErrorCode::CandidateRejected);
    }
}
