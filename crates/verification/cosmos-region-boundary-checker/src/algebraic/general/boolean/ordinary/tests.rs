use super::*;
use crate::{DirectedFragment, PublishedRegion, publish_integer_contours};
use crate::algebraic::{PublishedAlgebraicRegion, general::offset_published_region};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_runtime::LedgerState;

const CANCEL: CancellationToken<'static> = CancellationToken::empty();

fn rect(x: i32, y: i32, u: i32, v: i32) -> [DirectedFragment; 4] {
    let p = [[x,y],[u,y],[u,v],[x,v]];
    core::array::from_fn(|i| DirectedFragment::Segment { start: p[i], end: p[(i+1)%4] })
}

fn pair() -> (PublishedAlgebraicRegion, PublishedRegion) {
    let left = publish_integer_contours(&[&rect(0,0,30,4)], None, CANCEL, 0).unwrap();
    let wide = offset_published_region(&left, 0, CANCEL).unwrap();
    let right = publish_integer_contours(&[
        &rect(0,2,5,6), &rect(10,4,16,8), &rect(30,4,32,6),
    ], None, CANCEL, 0).unwrap();
    (wide, right)
}

#[test]
fn occurrence_roles_reject_a_missing_curve_and_an_extra_endpoint() {
    let (a,b) = pair();
    let inputs = [Input::Algebraic(&a), Input::Legacy(&b)];
    let ledger = budget(inputs, CANCEL, 0, WORKING_SET_LIMIT).unwrap();
    let mut g = Geometry::new(&ledger, CANCEL).unwrap();
    let (f, split) = source::stage(&mut g, inputs, &ledger).unwrap();
    with_overlay(&mut g, &f, split, inputs, MaterialBooleanOperation::Intersection, &ledger,
        |_, _, arrangement, coverage, ledger| {
            let mut chosen = strata::select(arrangement, coverage, ledger, CANCEL)?;
            let check = |s: &strata::Selected<'_>| strata::verify(arrangement, coverage, split, s, ledger, CANCEL);
            check(&chosen)?;
            let i = chosen.curves.as_slice().iter().position(|&s| s).unwrap();
            let v = arrangement.atoms.as_slice()[i].ends[0];
            chosen.curves.as_mut_slice()[i] = false;
            assert_eq!(check(&chosen).unwrap_err().code, ErrorCode::CandidateRejected);
            chosen.curves.as_mut_slice()[i] = true;
            chosen.points.as_mut_slice()[v] = true;
            assert_eq!(check(&chosen).unwrap_err().code, ErrorCode::CandidateRejected);
            chosen.points.as_mut_slice()[v] = false;
            let isolated = chosen.points.as_slice().iter().position(|&s| s).unwrap();
            chosen.points.as_mut_slice()[isolated] = false;
            assert_eq!(check(&chosen).unwrap_err().code, ErrorCode::CandidateRejected);
            Ok(())
        }).unwrap();
}

#[test]
fn three_results_are_atomic_even_at_final_cancellation() {
    let (a,b) = pair();
    let inputs = [Input::Algebraic(&a), Input::Legacy(&b)];
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(inputs, token, 0, WORKING_SET_LIMIT).unwrap();
    let parts = execute(inputs, token, &full, || {}).unwrap();
    assert_eq!((parts.area.piece_count(), parts.curves.len(), parts.points.len()), (4,1,1));
    assert_eq!(full.snapshot().state, LedgerState::ClosedWithResult);
    let peak = full.snapshot().high_water;
    let failed = budget(inputs, token, 0, peak - 1).unwrap();
    let error = execute(inputs, token, &failed, || panic!("不足时不提交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    let stop = budget(inputs, token, 0, peak).unwrap();
    let error = execute(inputs, token, &stop, || state.request_cancel()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water, peak);
    for report in [failed.snapshot(), stop.snapshot()] {
        assert_eq!((report.state, report.used, report.pending), (LedgerState::Sealed, report.exit, 0));
    }
    std::println!("普通交三部分同存受控峰值 {peak} 字节");
}

#[test]
fn aliased_operand_is_borrowed_once_even_with_empty_contact() {
    let (a,_) = pair();
    let same = [Input::Algebraic(&a); 2];
    let ledger = budget(same, CANCEL, 0, WORKING_SET_LIMIT).unwrap();
    assert_eq!(ledger.snapshot().borrowed, a.borrowed_bytes().unwrap());
    let result = execute(same, CANCEL, &ledger, || {}).unwrap();
    assert_eq!((result.curves.len(),result.points.len()), (0,0));
    let empty = PublishedAlgebraicRegion::empty();
    let pair = [Input::Algebraic(&a), Input::Algebraic(&empty)];
    let state = CancellationState::new();
    let zero = budget(pair, state.token(), 0, WORKING_SET_LIMIT).unwrap();
    let e = execute(pair, state.token(), &zero, || state.request_cancel()).err().unwrap();
    assert_eq!(e.stage, Some(ErrorStage::Commit));
    assert_eq!(zero.snapshot().state, LedgerState::Sealed);
}
