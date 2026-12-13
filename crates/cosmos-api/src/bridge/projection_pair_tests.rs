use super::{LineProjectionFrame, PAIR_CONTROL, Region, closest_projection_span, compare_projection_gap};
use crate::{CancellationState, ErrorCode};
use core::cmp::Ordering;

#[test]
fn active_cancel_state_moves_once_at_both_projection_budget_edges() {
    const LIMIT: u64 = 16 * 1024 * 1024 * 1024;
    let token_owner = CancellationState::new();
    let token = token_owner.token();
    let state = token.borrowed_state_bytes() as u64;
    assert!(state > 0);
    let frame = LineProjectionFrame::from_integers([0, 0], [1, 0]);
    let a = Region::rectangle([0, 1], [4, 3]).unwrap().project_onto_line(frame).unwrap();
    let b = Region::rectangle([6, 1], [8, 3]).unwrap().project_onto_line(frame).unwrap();
    for right in [&a, &b] {
        // 原生成本已含状态。跨层输入仍含该状态，故可容纳的 outer 要加回一次。
        let (order, cost) = a.compare_gap_nm_with_cost(right, 2, token).unwrap();
        assert_eq!(order, Some(if core::ptr::eq(&a, right) { Ordering::Less } else { Ordering::Equal }));
        let available = LIMIT - cost.peak_controlled_bytes - PAIR_CONTROL as u64 + state;
        assert_eq!(compare_projection_gap(&a, right, 2, available, token).unwrap(), order);
        let err = compare_projection_gap(&a, right, 2, available + 1, token).unwrap_err();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);

        let (_, cost) = a.closest_span_with_cost(right, token).unwrap();
        let available = LIMIT - cost.peak_controlled_bytes - PAIR_CONTROL as u64 + state;
        let span = closest_projection_span(&a, right, available, token).unwrap();
        assert_eq!(span.interval_count(), 1);
        drop(span);
        let err = closest_projection_span(&a, right, available + 1, token).err().unwrap();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
    }
    let err = compare_projection_gap(&a, &b, 2, 0, token).unwrap_err();
    assert_eq!(err.code, ErrorCode::InternalInvariantViolation);
    let err = closest_projection_span(&a, &b, u64::MAX, token).err().unwrap();
    assert_eq!(err.code, ErrorCode::RepresentationCapacityExceeded);
    token_owner.request_cancel();
    let err = compare_projection_gap(&a, &b, 2, LIMIT, token).unwrap_err();
    assert_eq!(err.code, ErrorCode::Cancelled);
    let err = closest_projection_span(&a, &b, LIMIT, token).err().unwrap();
    assert_eq!(err.code, ErrorCode::Cancelled);
}

#[test]
fn projection_set_and_reframe_keep_exactly_one_cancel_state_at_the_budget_limit() {
    const LIMIT: u64 = 16 * 1024 * 1024 * 1024;
    let stop = CancellationState::new();
    let token = stop.token();
    let state = token.borrowed_state_bytes() as u64;
    let frame = LineProjectionFrame::from_integers([0, 0], [1, 0]);
    let a = Region::rectangle([0, 1], [4, 3]).unwrap().project_onto_line(frame).unwrap();
    let b = Region::rectangle([4, 1], [8, 3]).unwrap().project_onto_line(frame).unwrap();
    let (_, cost) = a.intersect_with_cost(&b, token).unwrap();
    let full = LIMIT - cost.peak_controlled_bytes - PAIR_CONTROL as u64 + state;
    let common = super::intersect_projections(&a, &b, full, token).unwrap();
    assert_eq!(common.interval_count(), 1);
    drop(common);
    let error = super::intersect_projections(&a, &b, full + 1, token).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    let (_, cost) = a.unite_with_cost(&a, token).unwrap();
    let full = LIMIT - cost.peak_controlled_bytes - PAIR_CONTROL as u64 + state;
    assert_eq!(super::unite_projections(&a, &a, full, token).unwrap().interval_count(), 1);
    let error = super::unite_projections(&a, &a, full + 1, token).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);

    let target = LineProjectionFrame::from_integers([10, 0], [-2, 0]);
    let (_, cost) = a.reframe_with_cost(target, token).unwrap();
    let control = super::projection_outer(state, token).unwrap();
    let full = LIMIT - cost.peak_controlled_bytes - control + state;
    assert_eq!(super::reframe_projection(&a, target, full, token).unwrap().interval_count(), 1);
    let error = super::reframe_projection(&a, target, full + 1, token).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
}
