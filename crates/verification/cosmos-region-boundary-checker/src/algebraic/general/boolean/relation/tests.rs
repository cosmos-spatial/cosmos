use super::*;
use crate::{DirectedFragment, PublishedRegion, publish_integer_contours};
use crate::algebraic::general::offset_published_region;
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_runtime::LedgerState;

const CANCEL: CancellationToken<'static> = CancellationToken::empty();

fn rect(x: i32, u: i32) -> PublishedRegion {
    let p = [[x,0], [u,0], [u,4], [x,4]];
    let edges: [_; 4] = core::array::from_fn(|i| DirectedFragment::Segment { start: p[i], end: p[(i+1)%4] });
    publish_integer_contours(&[&edges], None, CANCEL, 0).unwrap()
}

#[test]
fn checker_rejects_a_wrong_face_a_missing_boundary_and_a_spurious_point() {
    let (a,b) = (rect(0,10), rect(10,20));
    let inputs = [Input::Legacy(&a), Input::Legacy(&b)];
    let ledger = budget(inputs, CANCEL, 0, WORKING_SET_LIMIT).unwrap();
    let mut g = Geometry::new(&ledger, CANCEL).unwrap();
    let (f, split) = source::stage(&mut g, inputs, &ledger).unwrap();
    with_overlay(&mut g, &f, split, inputs, MaterialBooleanOperation::Intersection, &ledger,
        |_, _, a, coverage, ledger| {
            let real = classify(a, coverage, CANCEL)?;
            let check = |r| verify(a, coverage, split, r, ledger, CANCEL);
            check(real)?;
            for (i,j,bad) in [(0,0,D::Area), (1,2,D::Empty), (1,1,D::Point), (0,1,D::Point)] {
                let mut changed = real;
                changed.cells[i][j] = bad;
                assert_eq!(check(changed).unwrap_err().code, ErrorCode::CandidateRejected);
            }
            Ok(())
        }).unwrap();
}

#[test]
fn shared_input_and_atomic_exit_on_budget_or_cancellation() {
    let a = rect(0,10);
    let same = [Input::Legacy(&a); 2];
    let alias = budget(same, CANCEL, 0, WORKING_SET_LIMIT).unwrap();
    assert_eq!(alias.snapshot().borrowed, a.borrowed_bytes().unwrap());
    assert!(execute(same, CANCEL, &alias, || {}).unwrap().same_set());
    let b = offset_published_region(&a, 2, CANCEL).unwrap();
    let inputs = [Input::Legacy(&a), Input::Algebraic(&b)];
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(inputs, token, 0, WORKING_SET_LIMIT).unwrap();
    assert!(execute(inputs, token, &full, || {}).unwrap().covered_by());
    let peak = full.snapshot().high_water;
    let low = budget(inputs, token, 0, peak-1).unwrap();
    let error = execute(inputs, token, &low, || panic!("不足时不提交")).unwrap_err();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    let stop = budget(inputs, token, 0, peak).unwrap();
    let error = execute(inputs, token, &stop, || state.request_cancel()).unwrap_err();
    assert_eq!((error.code,error.stage), (ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water, peak);
    for ledger in [&alias, &full, &low, &stop] {
        let b = ledger.snapshot();
        assert_eq!((b.state,b.used,b.pending), (LedgerState::Sealed,b.exit,0));
    }
    std::println!("区域关系混合输入受控峰值 {peak} 字节");
}
