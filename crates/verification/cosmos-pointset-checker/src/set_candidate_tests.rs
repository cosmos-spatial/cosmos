extern crate std;

use cosmos_foundation::{CancellationState, ErrorCode, ErrorStage};
use cosmos_diagnostics::{Cleanup, NumberFact, Operation, Publication, Trigger};
use cosmos_memory::SharedControlLayout;
use cosmos_runtime::LedgerState;

use crate::{
    PointBatch, PointSet, PointSetAdmission, PointSetOperationAdmission, RawPoint32,
    PointSetOperation::{Difference, Intersection, SymmetricDifference, Union},
};

fn certified(points: &[(i32, i32)]) -> PointSet {
    let rows: std::vec::Vec<_> = points.iter().map(|&(x, y)| RawPoint32::new(x, y)).collect();
    let admission = PointSetAdmission::admit(PointBatch::I32(&rows), None).unwrap();
    let mut build = admission.candidate(points.len() as u64).unwrap();
    for &(x, y) in points {
        build.append(x, y).unwrap();
    }
    build.verify().unwrap().publish().unwrap()
}

#[test]
fn wrong_candidates_fail_coverage_membership_or_order() {
    let a = certified(&[(-1, 0), (0, -3)]);
    let b = certified(&[(0, -3), (0, 5)]);
    for (op, wrong) in [
        (Union, &[(-1, 0), (0, -3)][..]),
        (Union, &[(-1, 0), (0, -3), (2, 0)][..]),
        (Union, &[(-1, 0), (0, -3), (0, -3)][..]),
        (Union, &[(0, -3), (-1, 0), (0, 5)][..]),
        (Intersection, &[(0, -3), (0, 5)][..]),
        (Intersection, &[][..]),
        (Difference, &[(0, 5)][..]),
        (SymmetricDifference, &[(-1, 0), (0, -3)][..]),
    ] {
        let admission = PointSetOperationAdmission::admit(&a, &b, op, None).unwrap();
        let mut candidate = admission.candidate(wrong.len() as u64).unwrap();
        for &(x, y) in wrong {
            candidate.append(x, y).unwrap();
        }
        let error = candidate.verify().err().expect("错误候选获得签发");
        assert_eq!(error.code, ErrorCode::CandidateRejected);
        assert_eq!(error.stage, Some(ErrorStage::CandidateValidation));
        let (facts, selected) = admission.finish_failure(error);
        assert_eq!(selected, error);
        assert_eq!(facts.operation, Operation::PointSetBoolean);
        assert_eq!(facts.trigger, Trigger::CandidateCheck);
        assert_eq!(facts.cleanup, Cleanup::Completed);
        let actual = admission.ledger.snapshot();
        assert_eq!(actual.state, LedgerState::Sealed);
        assert_eq!(actual.used, actual.exit);
        assert_eq!(actual.pending, 0);
    }
}

#[test]
fn identical_payload_is_charged_once_and_empty_needs_no_dynamic_storage() {
    let a = certified(&[(-1, 0), (0, 3)]);
    let alias = a.try_clone().unwrap();
    let equal = certified(&[(-1, 0), (0, 3)]);
    let wrap = size_of::<PointSet>() as u64;
    let control = SharedControlLayout::<u64>::for_type().unwrap().allocation_bytes();
    let store = control + 2 * size_of::<u64>() as u64;
    let state = CancellationState::new();
    let state_bytes = size_of_val(&state) as u64;
    for (right, expected) in [(&a, wrap + store), (&alias, 2 * wrap + store), (&equal, 2 * (wrap + store))] {
        let admission = PointSetOperationAdmission::admit(
            &a, right, SymmetricDifference, Some(&state),
        ).unwrap();
        let initial = admission.ledger.snapshot();
        assert_eq!(initial.borrowed, expected + state_bytes);
        let result = admission.candidate(0).unwrap().verify().unwrap().publish().unwrap();
        assert!(result.is_empty());
        assert_eq!(result.storage_bytes(), 0);
        let closed = admission.ledger.snapshot();
        assert_eq!(closed.high_water, initial.borrowed + initial.exit);
        assert_eq!(closed.used, closed.exit);
        assert_eq!(closed.state, LedgerState::Sealed);
        if core::ptr::eq(right, &a) || core::ptr::eq(right, &alias) {
            assert_eq!(closed.reserved, closed.high_water);
        }
    }
}

#[test]
fn cancellation_at_validation_and_final_commit_releases_charges() {
    let a = certified(&[(-7, 3)]);
    let b = PointSet::default();
    for when in [ErrorStage::CandidateValidation, ErrorStage::Commit] {
        let state = CancellationState::new();
        let admission =
            PointSetOperationAdmission::admit(&a, &b, Difference, Some(&state)).unwrap();
        let mut candidate = admission.candidate(1).unwrap();
        candidate.append(-7, 3).unwrap();
        let error = if when == ErrorStage::CandidateValidation {
            candidate.verify_after(|| {
                let frozen = admission.ledger.snapshot();
                assert_eq!(frozen.used, frozen.exit + 8);
                state.request_cancel();
            }, &mut |_| {}).err().unwrap()
        } else {
            candidate.verify().unwrap().publish_after(|| {
                let prepared = admission.ledger.snapshot();
                assert_eq!(prepared.used, prepared.exit + 8 + admission.shared_bytes());
                state.request_cancel();
            }).err().unwrap()
        };
        assert_eq!(error.code, ErrorCode::Cancelled);
        assert_eq!(error.stage, Some(when));
        let (facts, selected) = admission.finish_failure(error);
        assert_eq!(selected, error);
        assert_eq!(facts.cleanup, Cleanup::Completed);
        let closed = admission.ledger.snapshot();
        assert_eq!(closed.state, LedgerState::Sealed);
        assert_eq!(closed.used, closed.exit);
        assert_eq!(closed.pending, 0);
        assert_eq!(a.get(0u64).unwrap().x(), -7);
    }
}

#[test]
fn cancellation_within_one_membership_skip_reclaims_frozen_candidate() {
    let common = (100, -3);
    let a = certified(&[common]);
    let rows: std::vec::Vec<_> = (-600..0)
        .map(|x| (x, 0))
        .chain(core::iter::once(common))
        .collect();
    let b = certified(&rows);
    let state = CancellationState::new();
    let admission =
        PointSetOperationAdmission::admit(&a, &b, Intersection, Some(&state)).unwrap();
    let mut candidate = admission.candidate(1).unwrap();
    candidate.append(common.0, common.1).unwrap();

    let mut checkpoints = 0;
    let outcome = candidate.verify_after(|| {}, &mut |skipped| {
        checkpoints += 1;
        // 这一次查找要跨过 600 点。若此处未受理，会先到第 512 项，
        // 无法靠返回外层后的取消观察使本用例通过。
        assert_eq!(skipped, 256, "未在第一次内部检查点退出");
        assert!(!state.token().is_cancelled());
        let frozen = admission.ledger.snapshot();
        assert_eq!(frozen.used, frozen.exit + size_of::<u64>() as u64);
        assert_eq!(frozen.pending, 0);
        state.request_cancel();
    });
    assert_eq!(checkpoints, 1);
    let error = outcome.err().expect("取消的查找签发了候选");
    assert_eq!(error.code, ErrorCode::Cancelled);
    assert_eq!(error.stage, Some(ErrorStage::CandidateValidation));
    assert_eq!(error.input_index, None);

    let restored = admission.ledger.snapshot();
    assert_eq!(restored.state, LedgerState::Open);
    assert_eq!(restored.used, restored.exit);
    assert_eq!(restored.pending, 0);
    assert_eq!(restored.high_water, restored.borrowed + restored.exit + size_of::<u64>() as u64);
    let (facts, selected) = admission.finish_failure(error);
    assert_eq!(selected, error);
    assert_eq!(facts.publication, Publication::NotPublished);
    assert_eq!(facts.cleanup, Cleanup::Completed);
    assert_eq!(admission.ledger.snapshot().state, LedgerState::Sealed);
}

#[test]
fn exhausted_reservation_refuses_allocation_and_reports_the_actual_request() {
    let a = certified(&[(0, 0)]);
    let admission = PointSetOperationAdmission::admit(&a, &a, Union, None).unwrap();
    let initial = admission.ledger.snapshot();
    let pending = admission.ledger.lock(initial.reserved - initial.high_water).unwrap();
    let error = admission.candidate(1).err().unwrap();
    pending.cancel();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    assert_eq!(error.stage, Some(ErrorStage::CandidateConstruction));
    let (facts, selected) = admission.finish_failure(error);
    assert_eq!(selected, error);
    assert_eq!(facts.trigger, Trigger::ByteBudget {
        requested: NumberFact::Known(8),
        available: NumberFact::Known(0),
    });
    let closed = admission.ledger.snapshot();
    assert_eq!(closed.state, LedgerState::Sealed);
    assert_eq!(closed.used, closed.exit);
    assert_eq!(closed.pending, 0);
}
