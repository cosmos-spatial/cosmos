use super::{
    LineProjectionFrame as Frame, curve_source::Curves, entry::{borrowed_bytes, control, execute}, parts::{self, Parts},
    point_source::Points, source::Source, tests::{AXIS, CANCEL, area, clean, rectangle},
};
use crate::{PublishedOrdinaryIntersection, ordinary_intersection_published_regions_with_outer_control,
    region_boolean::WORKING_SET_LIMIT};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_runtime::ResourceLedger;

fn mixed() -> PublishedOrdinaryIntersection {
    let [a, b, c] = [[0, 0, 4, 4], [10, 0, 12, 2], [20, 0, 22, 2]].map(rectangle);
    let [d, e, f] = [[2, 2, 6, 6], [12, 0, 14, 2], [22, 2, 24, 4]].map(rectangle);
    let left = area(&[&a, &b, &c]);
    let right = area(&[&d, &e, &f]);
    ordinary_intersection_published_regions_with_outer_control(&left, &right, CANCEL, 0).unwrap()
}

fn ledger(source: Source<'_>, cancel: CancellationToken<'_>, limit: u64) -> ResourceLedger {
    let borrowed = borrowed_bytes(source, AXIS, cancel).unwrap();
    let fixed = control(parts::control(0).unwrap()).unwrap();
    ResourceLedger::new(borrowed, fixed, limit, WORKING_SET_LIMIT).unwrap()
}

#[test]
fn rejects_a_replaced_point_or_transposed_source_numbers_even_if_the_union_is_unchanged() {
    let (a, c, p) = mixed();
    let parts = Parts::new(Some(&a), Curves::Contacts(&c), Points::Contacts(&p)).unwrap();
    let source = Source::Parts(&parts);
    assert_eq!((source.edge_count(), source.count()), (5, 6));
    for swap in [false, true] {
        let attempt = ledger(source, CANCEL, WORKING_SET_LIMIT);
        let result = execute(source, AXIS, &attempt, CANCEL, |ranges| {
            // 曲段投到 12，独立点投到 22。对调原号仍保留正确闭并集。
            if swap { ranges.swap(4, 5); } else { ranges[5] = ranges[4]; }
        }, |_| {}, || panic!("原始项不匹配不应进入提交"));
        assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
        clean(&attempt);
    }
    let attempt = ledger(source, CANCEL, WORKING_SET_LIMIT);
    let result = execute(source, AXIS, &attempt, CANCEL, |_| {}, |words| {
        let row = words[3] as usize;
        assert_eq!(words[row], 1);
        words[row] = 0;
    }, || panic!("伪造冻结单点类型不应进入提交"));
    assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
    clean(&attempt);
}

#[test]
fn shared_parameters_and_cancellation_state_only_count_once() {
    let (a, c, p) = mixed();
    let frame = Frame::from_limbs(
        [p.point(0).unwrap().0[0].center().into(), c.curve(0).unwrap().endpoints[0].0[0].center().into()],
        a.point(0).unwrap().0.map(|v| v.center().into()),
    );
    let borrowed = a.borrowed_bytes().unwrap() + c.borrowed_bytes().unwrap() + p.borrowed_bytes().unwrap();
    let state = CancellationState::new();
    for token in [CANCEL, state.token()] {
        let (_, cost) = parts::project_ordinary_parts(&a, &c, &p, frame, token, 0).unwrap();
        assert_eq!(cost.borrowed_bytes, borrowed + token.borrowed_state_bytes() as u64);
        assert_eq!(cost.projected_edge_count, 5);
    }
}

#[test]
fn all_three_parts_release_scratch_on_budget_or_late_cancel() {
    let (a, c, p) = mixed();
    let parts = Parts::new(Some(&a), Curves::Contacts(&c), Points::Contacts(&p)).unwrap();
    let source = Source::Parts(&parts);
    let state = CancellationState::new();
    let token = state.token();
    let full = ledger(source, token, WORKING_SET_LIMIT);
    let (result, cost) = execute(source, AXIS, &full, token, |_| {}, |_| {}, || {}).unwrap();
    assert_eq!(result.interval_count(), 3);
    let peak = cost.peak_controlled_bytes;
    println!("三部分投影内部样本峰值 {peak}");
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
