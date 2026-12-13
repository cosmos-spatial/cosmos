use super::{
    entry::{control, execute},
    super::{LineProjectionFrame as Frame, PublishedLineProjection as Projection,
        project_published_region, sets::borrowed, tests::{CANCEL, area, rectangle, clean}},
};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::cmp::Ordering::{Equal, Less, Greater};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_runtime::ResourceLedger;

fn pair() -> [Projection; 2] {
    let axis = Frame::from_integers([8, -3], [-2, 0]);
    [[0, 0, 5, 10], [12, 1, 18, 7]].map(|bounds| {
        project_published_region(&area(&[&rectangle(bounds)]), axis, CANCEL, 0).unwrap().0
    })
}

fn ledger(inputs: [&Projection; 2], token: CancellationToken<'_>, limit: u64) -> ResourceLedger {
    ResourceLedger::new(borrowed(inputs, token).unwrap(), control().unwrap(), limit, WORKING_SET_LIMIT).unwrap()
}

#[test]
fn changing_the_scalar_or_dropping_a_nonempty_answer_fails_validation() {
    let [a, b] = pair();
    for forged in [Some(Less), None, Some(Greater)] {
        let ledger = ledger([&a, &b], CANCEL, WORKING_SET_LIMIT);
        let err = execute([&a, &b], 7, &ledger, CANCEL, |v| {
            assert_eq!(*v, Some(Equal));
            *v = forged;
        }, || panic!("不得交付")).err().unwrap();
        assert_eq!(err.code, ErrorCode::CandidateRejected);
        clean(&ledger);
    }
}

#[test]
fn exact_peak_single_borrow_and_late_cancellation_release_all_scratch() {
    let [a, b] = pair();
    let (order, cost) = a.compare_gap_nm_with_cost(&a, 9, CANCEL).unwrap();
    assert_eq!(order, Some(Less));
    assert_eq!(cost.borrowed_bytes, a.allocation_bytes() + core::mem::size_of_val(&a) as u64);
    let inputs = [&a, &b];
    let state = CancellationState::new();
    let token = state.token();
    let (order, cost) = a.compare_gap_nm_with_cost(&b, 7, token).unwrap();
    assert_eq!(order, Some(Equal));
    assert_eq!(cost.borrowed_bytes, a.allocation_bytes() + b.allocation_bytes()
        + 2 * core::mem::size_of_val(&a) as u64 + token.borrowed_state_bytes() as u64);
    let peak = cost.peak_controlled_bytes;
    println!("投影阈值内测峰值 {peak}");
    let exact = ledger(inputs, token, peak);
    assert_eq!(execute(inputs, 7, &exact, token, |_| {}, || {}).unwrap().0, Some(Equal));
    clean(&exact);
    let low = ledger(inputs, token, peak - 1);
    let err = execute(inputs, 7, &low, token, |_| {}, || panic!("不得交付")).err().unwrap();
    assert_eq!(err.code, ErrorCode::BudgetExceeded);
    clean(&low);
    for stage in [ErrorStage::CandidateValidation, ErrorStage::Commit] {
        let state = CancellationState::new();
        let current = ledger(inputs, state.token(), peak);
        let err = execute(inputs, 7, &current, state.token(),
            |_| { if stage == ErrorStage::CandidateValidation { state.request_cancel(); } },
            || { if stage == ErrorStage::Commit { state.request_cancel(); } },
        ).err().unwrap();
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(stage)));
        clean(&current);
    }
}
