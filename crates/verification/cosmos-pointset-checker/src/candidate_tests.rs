use cosmos_foundation::{CancellationState, Error, ErrorCode, ErrorStage};
use cosmos_memory::SharedControlLayout;
use cosmos_runtime::LedgerState;

use crate::{
    PointBatch, PointSetAdmission, RawPoint32, RawPoint64,
    bounds::{BYTE_LIMIT, InputLayout, POINT_LIMIT, Plan},
};

fn assert_candidate_rejected(raw: &[RawPoint32], proposed: &[(i32, i32)]) {
    let admission = PointSetAdmission::admit(PointBatch::I32(raw), None).unwrap();
    let mut candidate = admission.candidate(proposed.len() as u64).unwrap();
    for &(x, y) in proposed {
        candidate.append(x, y).unwrap();
    }
    let attempted = candidate.verify();
    let error = attempted.err().expect("错误候选获得了签发");
    assert_eq!(error.code, ErrorCode::CandidateRejected);
    assert_eq!(error.stage, Some(ErrorStage::CandidateValidation));
    assert_eq!(error.input_index, None);
    let restored = admission.ledger.snapshot();
    assert_eq!(restored.used, restored.exit);
    assert_eq!(restored.pending, 0);
    assert_eq!(admission.fail(error), error);
    assert_eq!(admission.ledger.snapshot().state, LedgerState::Sealed);
}

#[test]
fn rejects_sorted_candidate_missing_input() {
    let raw = [
        RawPoint32::new(0, 0),
        RawPoint32::new(0, 1),
        RawPoint32::new(1, 1),
    ];
    assert_candidate_rejected(&raw, &[(0, 0), (1, 1)]);
}

#[test]
fn rejects_sorted_candidate_with_uncovered_output() {
    let raw = [
        RawPoint32::new(-2, 4),
        RawPoint32::new(2, 4),
        RawPoint32::new(-2, 4),
    ];
    assert_candidate_rejected(&raw, &[(-2, 4), (0, 4), (2, 4)]);
}

#[test]
fn does_not_accept_when_bitmap_fills_before_last_raw_record() {
    let raw = [
        RawPoint32::new(-1, 2),
        RawPoint32::new(3, 4),
        RawPoint32::new(5, 6),
    ];
    assert_candidate_rejected(&raw, &[(-1, 2), (3, 4)]);
}

#[test]
fn rejects_duplicate_reversed_illegal_and_false_empty_candidates() {
    let raw = [RawPoint32::new(0, 0), RawPoint32::new(0, 1)];
    assert_candidate_rejected(&raw, &[(0, 0), (0, 0)]);
    assert_candidate_rejected(&raw, &[(0, 1), (0, 0)]);
    assert_candidate_rejected(&raw, &[(0, 0), (1_000_000_001, 0)]);
    assert_candidate_rejected(&raw, &[]);
}

#[test]
fn independently_accepts_partial_last_bitmap_byte() {
    let raw = [
        RawPoint32::new(1, 2),
        RawPoint32::new(-4, 2),
        RawPoint32::new(1, -3),
        RawPoint32::new(1, 2),
    ];
    let admission = PointSetAdmission::admit(PointBatch::I32(&raw), None).unwrap();
    let mut candidate = admission.candidate(3).unwrap();
    for (x, y) in [(-4, 2), (1, -3), (1, 2)] {
        candidate.append(x, y).unwrap();
    }
    let verified = candidate.verify().unwrap();
    let verified_snapshot = admission.ledger.snapshot();
    assert_eq!(verified_snapshot.used, verified_snapshot.exit + 3 * 8);
    let result = verified.publish().unwrap();
    let committed = admission.ledger.snapshot();
    assert_eq!(result.len(), 3);
    assert_eq!(committed.state, LedgerState::ClosedWithResult);
    let control_bytes = SharedControlLayout::<u64>::for_type()
        .unwrap()
        .allocation_bytes();
    assert_eq!(committed.used, committed.exit + 3 * 8 + control_bytes);
}

#[test]
fn cancellation_after_control_allocation_releases_actual_owner_and_control() {
    let raw = [RawPoint64::new(-17, 29)];
    let state = CancellationState::new();
    let admission = PointSetAdmission::admit(PointBatch::I64(&raw), Some(&state)).unwrap();
    let mut candidate = admission.candidate(1).unwrap();
    candidate.append(-17, 29).unwrap();
    let checked = candidate.verify().unwrap();
    let shared = SharedControlLayout::<u64>::for_type()
        .unwrap()
        .allocation_bytes();
    let outcome = checked.publish_after(|| {
        let actual = admission.ledger.snapshot();
        assert_eq!(actual.used, actual.exit + 8 + shared);
        assert_eq!(actual.pending, 0);
        state.request_cancel();
    });
    let error = outcome.err().unwrap();
    assert_eq!(
        error,
        Error {
            code: ErrorCode::Cancelled,
            stage: Some(ErrorStage::Commit),
            input_index: None
        }
    );
    let restored = admission.ledger.snapshot();
    assert_eq!(restored.used, restored.exit);
    assert_eq!(restored.pending, 0);
    assert_eq!(
        restored.high_water,
        restored.borrowed + restored.exit + 8 + shared
    );
    assert_eq!(admission.fail(error), error);
    assert_eq!(admission.ledger.snapshot().state, LedgerState::Sealed);
}

#[test]
fn empty_check_and_commit_use_no_dynamic_storage_and_can_cancel() {
    let state = CancellationState::new();
    let admission = PointSetAdmission::admit(PointBatch::I64(&[]), Some(&state)).unwrap();
    let checked = admission.candidate(0).unwrap().verify().unwrap();
    let outcome = checked.publish_after(|| {
        let snapshot = admission.ledger.snapshot();
        assert_eq!(snapshot.used, snapshot.exit);
        assert_eq!(snapshot.high_water, snapshot.borrowed + snapshot.exit);
        assert_eq!(snapshot.high_water, snapshot.reserved);
        state.request_cancel();
    });
    let error = outcome.err().unwrap();
    assert_eq!(error.stage, Some(ErrorStage::Commit));
    assert_eq!(error.code, ErrorCode::Cancelled);
    assert_eq!(admission.fail(error), error);
}

#[test]
fn reserves_upper_bound_and_tracks_real_concurrent_capacity() {
    let raw = [RawPoint64::new(-27, 49); 19];
    let state = CancellationState::new();
    let source = PointBatch::I64(&raw);
    let admission = PointSetAdmission::admit(source, Some(&state)).unwrap();
    let initial = admission.ledger.snapshot();
    let bytes = raw.len() as u64 * 8;
    assert_eq!(
        initial.borrowed,
        size_of_val(&raw) as u64 + size_of_val(&state) as u64
    );
    assert_eq!(initial.used, initial.exit);
    assert_eq!(
        initial.reserved,
        initial.borrowed + initial.exit + bytes * 4
    );
    let key = admission.sort_buffer().unwrap();
    let left = admission.sort_buffer().unwrap();
    let right = admission.sort_buffer().unwrap();
    let mut candidate = admission.candidate(1).unwrap();
    let overlap = admission.ledger.snapshot();
    assert_eq!(overlap.used, overlap.exit + 3 * bytes + 8);
    assert_eq!(overlap.high_water, overlap.borrowed + overlap.used);
    drop((key, left, right));
    candidate.append(-27, 49).unwrap();
    let checked = candidate.verify().unwrap();
    assert_eq!(admission.ledger.snapshot().used, initial.exit + 8);
    assert_eq!(checked.publish().unwrap().len(), 1);

    let max_layout = InputLayout::new(source, POINT_LIMIT, Some(&state)).unwrap();
    let max_plan = Plan::new(max_layout, POINT_LIMIT, 0).unwrap();
    let expected_borrowed =
        u128::from(POINT_LIMIT) * size_of::<RawPoint64>() as u128 + size_of_val(&state) as u128;
    let expected_dynamic = u128::from(POINT_LIMIT) * 4 * size_of::<u64>() as u128;
    assert_eq!(u128::from(max_plan.borrowed), expected_borrowed);
    assert_eq!(u128::from(max_plan.dynamic_peak), expected_dynamic);
    assert_eq!(
        u128::from(max_plan.total),
        expected_borrowed + expected_dynamic + u128::from(max_plan.fixed)
    );
    assert!(max_plan.total < BYTE_LIMIT);
}

#[test]
fn cancellation_in_second_checker_input_chunk_reclaims_frozen_owner_and_bitmap() {
    let raw = [RawPoint32::new(-17, 29); crate::bounds::CHUNK * 2 + 1];
    let state = CancellationState::new();
    let admission = PointSetAdmission::admit(PointBatch::I32(&raw), Some(&state)).unwrap();
    let mut candidate = admission.candidate(1).unwrap();
    candidate.append(-17, 29).unwrap();
    let mut seen_chunks = 0;
    let outcome = candidate.verify_after(|index| {
        seen_chunks += 1;
        let actual = admission.ledger.snapshot();
        assert_eq!(actual.used, actual.exit + 8 + 1);
        assert_eq!(actual.pending, 0);
        if index == crate::bounds::CHUNK {
            state.request_cancel();
        }
    });
    assert_eq!(seen_chunks, 2);
    let error = outcome.err().expect("取消的实际输入扫描签发了凭据");
    assert_eq!(
        error,
        Error {
            code: ErrorCode::Cancelled,
            stage: Some(ErrorStage::CandidateValidation),
            input_index: None
        }
    );
    let restored = admission.ledger.snapshot();
    assert_eq!(restored.used, restored.exit);
    assert_eq!(restored.pending, 0);
    assert_eq!(
        restored.high_water,
        restored.borrowed + restored.exit + 8 + 1
    );
    assert_eq!(admission.fail(error), error);
    assert_eq!(admission.ledger.snapshot().state, LedgerState::Sealed);
}

#[test]
fn cleanup_preserves_failed_sort_request_size_and_budget_at_fault() {
    use cosmos_diagnostics::{Cleanup, NumberFact, Resource, Trigger};

    let raw = [RawPoint32::new(-17, 29); 19];
    let admission = PointSetAdmission::admit(PointBatch::I32(&raw), None).unwrap();
    let snapshot = admission.ledger.snapshot();
    let kept = admission.sort_buffer().unwrap();
    let occupied = admission.ledger.snapshot();
    let hold = admission
        .ledger
        .lock(occupied.reserved - occupied.borrowed - occupied.used)
        .unwrap();
    let error = admission.sort_buffer().err().expect("额度已耗尽");
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    assert_eq!(error.stage, Some(ErrorStage::CandidateConstruction));
    hold.cancel();
    drop(kept);

    let (facts, selected) = admission.finish_failure(error);
    assert_eq!(selected, error);
    assert_eq!(facts.original.error, error);
    assert_eq!(
        facts.trigger,
        Trigger::ByteBudget {
            requested: NumberFact::Known(152),
            available: NumberFact::Known(0),
        }
    );
    assert_eq!(facts.cleanup, Cleanup::Completed);
    match facts.resource {
        Resource::ObservedWithPlan {
            current_request,
            used,
            pending,
            ..
        } => {
            assert_eq!(current_request, NumberFact::Known(152));
            assert_eq!(used, snapshot.exit);
            assert_eq!(pending, 0);
        }
        other => panic!("缺失真实账目 {other:?}"),
    }
    assert_eq!(admission.ledger.snapshot().state, LedgerState::Sealed);
}
