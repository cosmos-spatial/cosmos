use super::{
    LineProjectionFrame as Frame, curve_source::Curves, entry::{borrowed_bytes, control, execute},
    parts::{self, Parts}, point_source::Points, source::Source, tests::{AXIS, CANCEL, clean},
};
use crate::region_boolean::{DirectedFragment, WORKING_SET_LIMIT};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_intersection::ContourClosure::Open;
use cosmos_runtime::ResourceLedger;
use cosmos_support_checker::{
    DirectedContour, PublishedOrdinarySupportIntersection, PublishedSupport, ordinary_intersection_published_supports,
    publish_integer_support,
};

fn support(rows: &[[[i32; 2]; 2]]) -> PublishedSupport {
    let segments: Vec<_> = rows.iter().map(|&[start, end]| DirectedFragment::Segment { start, end }).collect();
    let contours: Vec<_> = segments.iter().map(|s| DirectedContour {
        closure: Open, fragments: core::slice::from_ref(s),
    }).collect();
    publish_integer_support(&contours, CANCEL, 0).unwrap()
}

fn mixed() -> PublishedOrdinarySupportIntersection {
    let a = support(&[[[0, 4], [20, 4]]]);
    let b = support(&[[[8, 4], [2, 4]], [[12, 3], [12, 6]], [[18, 4], [18, 10]]]);
    ordinary_intersection_published_supports(&a, &b, CANCEL, 0).unwrap()
}

fn ledger(source: Source<'_>, token: CancellationToken<'_>, limit: u64) -> ResourceLedger {
    let fixed = control(parts::control(0).unwrap()).unwrap();
    ResourceLedger::new(borrowed_bytes(source, AXIS, token).unwrap(), fixed, limit, WORKING_SET_LIMIT).unwrap()
}

#[test]
fn a_correct_union_does_not_authorize_permuted_contacts_or_a_misplaced_curve() {
    let (c, p) = mixed();
    let parts = Parts::new(None, Curves::Wire(&c), Points::Wire(&p)).unwrap();
    let source = Source::Parts(&parts);
    assert_eq!((source.edge_count(), source.count()), (1, 3));
    for i in [0, 1] {
        let attempt = ledger(source, CANCEL, WORKING_SET_LIMIT);
        let result = execute(source, AXIS, &attempt, CANCEL, |items| items.swap(i, 2),
            |_| {}, || panic!("错绑不应进入提交"));
        assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
        clean(&attempt);
    }
}

#[test]
fn wire_and_contacts_own_the_frame_limbs_and_failure_releases_all_charges() {
    let (c, p) = mixed();
    let frame = Frame::from_limbs(
        c.point(0).unwrap().0.map(|v| v.center().into()), p.point(1).unwrap().0.map(|v| v.center().into()),
    );
    let state = CancellationState::new();
    let token = state.token();
    let (_, cost) = parts::project_wire_parts(&c, &p, frame, token, 0).unwrap();
    let expected = c.borrowed_bytes().unwrap() + p.borrowed_bytes().unwrap() + token.borrowed_state_bytes() as u64;
    assert_eq!(cost.borrowed_bytes, expected);
    assert_eq!(cost.projected_edge_count, 1);
    let (_, cost) = parts::project_wire_parts(&c, &p, AXIS, token, 0).unwrap();
    let peak = cost.peak_controlled_bytes;
    println!("线集普通交投影内部样本峰值 {peak}");
    let parts = Parts::new(None, Curves::Wire(&c), Points::Wire(&p)).unwrap();
    let source = Source::Parts(&parts);
    let tight = ledger(source, token, peak - 1);
    let error = execute(source, AXIS, &tight, token, |_| {}, |_| {}, || {}).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    clean(&tight);
    let exact = ledger(source, token, peak);
    let attempt = execute(source, AXIS, &exact, token, |_| {}, |_| {}, || { state.request_cancel(); });
    let error = attempt.err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    clean(&exact);
}
