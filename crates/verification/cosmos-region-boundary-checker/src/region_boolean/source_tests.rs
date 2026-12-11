use super::{ArcDirection, TOKEN, circle, release};
use crate::region_boolean::{Execution, LineArc, WORKING_SET_LIMIT};
use cosmos_foundation::ErrorCode;
use cosmos_runtime::ResourceLedger;

#[test]
fn immutable_projection_rejects_exchanged_roles_and_foreign_contour_slice() {
    let a = release(circle(0, 2, ArcDirection::Counterclockwise));
    let b = release(circle(0, 2, ArcDirection::Counterclockwise));
    let ledger = ResourceLedger::new(0, 0, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let execution = Execution { ledger: &ledger, cancel: TOKEN, domain: LineArc };
    execution.with_contours([&a, &b], |source| {
        let contour = source.contours();
        source.verify([&a, &b], contour, TOKEN)?;
        assert_eq!(source.verify([&b, &a], contour, TOKEN).unwrap_err().code, ErrorCode::CandidateRejected);
        let swapped = [&contour[1], &contour[0]].map(|row| cosmos_intersection::ContourInput {
            fragments: row.fragments, closure: row.closure,
        });
        assert_eq!(source.verify([&a, &b], &swapped, TOKEN).unwrap_err().code, ErrorCode::CandidateRejected);
        execution.with_contours([&a, &b], |foreign| {
            assert_eq!(source.verify([&a, &b], foreign.contours(), TOKEN).unwrap_err().code, ErrorCode::CandidateRejected);
            Ok(())
        })
    }).unwrap();
    assert_eq!(ledger.snapshot().used, 0);
    assert_eq!(ledger.snapshot().pending, 0);
}

#[test]
fn empty_projection_is_bound_to_its_own_live_scope() {
    let empty = release([]);
    let ledger = ResourceLedger::new(0, 0, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let execution = Execution { ledger: &ledger, cancel: TOKEN, domain: LineArc };
    execution.with_contours([&empty], |source| {
        assert!(source.contours().is_empty());
        source.verify([&empty], source.contours(), TOKEN)?;
        execution.with_contours([&empty], |foreign| {
            assert!(foreign.contours().is_empty());
            assert_eq!(source.verify([&empty], foreign.contours(), TOKEN).unwrap_err().code, ErrorCode::CandidateRejected);
            Ok(())
        })
    }).unwrap();
}

#[test]
fn segment_domain_rejects_an_arc_before_dynamic_scratch() {
    use crate::region_boolean::{Intersection, SegmentsOnly, borrowed_bytes, control_bytes, run};
    use cosmos_runtime::LedgerState;

    let arc = release(circle(0, 2, ArcDirection::Counterclockwise));
    let empty = release([]);
    let borrowed = borrowed_bytes(&arc, &empty).unwrap();
    let exit = control_bytes(SegmentsOnly).unwrap();
    let fixed = borrowed + exit;
    let ledger = ResourceLedger::new(borrowed, exit, fixed, fixed).unwrap();
    let error = run([&arc, &empty], Intersection, SegmentsOnly, &ledger, TOKEN, || {
        panic!("域外圆弧不得进入提交")
    }).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::ContractMismatch, Some(cosmos_foundation::ErrorStage::InputValidation)));
    let state = ledger.snapshot();
    assert_eq!((state.state, state.used, state.pending, state.high_water), (LedgerState::Sealed, exit, 0, fixed));
}
