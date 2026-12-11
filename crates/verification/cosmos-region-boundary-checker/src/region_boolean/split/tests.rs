use super::*;
use crate::DirectedFragment::Segment;
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::ContourClosure::Open;
use cosmos_runtime::LedgerState;
use cosmos_support_checker::{DirectedContour, publish_integer_support};

#[test]
fn prepared_parts_are_released_on_budget_and_final_cancellation() {
    let token = CancellationToken::empty();
    let vertices = [[0, 0], [12, 0], [12, 8], [0, 8]];
    let boundary = core::array::from_fn::<_, 4, _>(|i| Segment { start: vertices[i], end: vertices[(i+1)%4] });
    let region = super::super::publish_integer_contours(&[&boundary], None, token, 0).unwrap();
    let fragments = [Segment { start: [-2, 4], end: [14, 4] }];
    let wire = publish_integer_support(&[DirectedContour { fragments: &fragments, closure: Open }], token, 0).unwrap();
    let borrowed = region.borrowed_bytes().unwrap() + wire.borrowed_bytes().unwrap();
    let fixed = control_bytes(0).unwrap();
    let ledger = |limit| ResourceLedger::new(borrowed, fixed, limit, limit).unwrap();
    let success = ledger(WORKING_SET_LIMIT);
    let pieces = run(&region, &wire, &success, token, || {}).unwrap();
    let completed = success.snapshot();
    assert_eq!((pieces.len(), completed.state), (2, LedgerState::ClosedWithResult));

    let tight = ledger(completed.high_water - 1);
    let error = run(&region, &wire, &tight, token, || panic!("超额后不得进入移交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    let state = CancellationState::new();
    let cancelled = ledger(WORKING_SET_LIMIT);
    let error = run(&region, &wire, &cancelled, state.token(), || {
        let before = cancelled.snapshot();
        assert_eq!((before.state, before.used, before.pending), (LedgerState::Open, completed.used, 0));
        state.request_cancel();
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    for account in [&tight, &cancelled] {
        let end = account.snapshot();
        assert_eq!((end.state, end.used, end.pending), (LedgerState::Sealed, fixed, 0));
    }
    drop((region, wire, success));
    let whole_piece = pieces.extract(0, token, 0).unwrap();
    drop(pieces);
    assert_eq!(whole_piece.edge_count(), 4);
    println!("两件同账受控峰值 {} B，成功冻结目录和成品占 {} B", completed.high_water, completed.used - fixed);
}
