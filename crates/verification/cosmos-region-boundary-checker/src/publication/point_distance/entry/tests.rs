use super::*;
use super::super::result;
use crate::{DirectedFragment, publication::numbers::Record, publish_integer_contours};
use cosmos_foundation::ErrorCode;
use cosmos_pointset_checker::RawPoint32;
use cosmos_runtime::LedgerState;

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn rectangle(x: i32, u: i32) -> [DirectedFragment; 4] {
    let points = [[x, -2], [u, -2], [u, 2], [x, 2]];
    core::array::from_fn(|i| DirectedFragment::Segment { start: points[i], end: points[(i + 1) % 4] })
}

fn assert_closed(ledger: &ResourceLedger) {
    let state = ledger.snapshot();
    assert_eq!(state.state, LedgerState::Sealed);
    assert_eq!(state.pending, 0);
    assert_eq!(state.used, state.exit);
}

#[test]
fn distance_certificate_rejects_valid_record_with_lost_tie_and_foreign_source() {
    let source = publish_integer_contours(&[&rectangle(-5, -4), &rectangle(4, 5)], None, TOKEN, 0).unwrap();
    let foreign = publish_integer_contours(&[&rectangle(6, 7)], None, TOKEN, 0).unwrap();
    let q = [p(0, 0)];
    let good = distance_to_published_region(&source, &q, TOKEN, 0).unwrap();
    assert_eq!(good.get(0).unwrap().nearest.unwrap().point_count(), 2);

    let ledger = admission(&source, &q, Target::Material, TOKEN, 0, WORKING_SET_LIMIT).unwrap();
    let lost = execute(&source, &q, &ledger, Target::Material, TOKEN, true, |rows| {
        let all = rows.as_slice();
        let mut row = Record::new(&all[all[0] as usize..]);
        row.take(3).unwrap();
        row.coordinate().unwrap();
        let count = all.len() - row.remaining().len();
        assert_eq!(all[count..count + 2], [2, 0]);
        let point_start = count + 3;
        let mut first = Record::new(&all[point_start..]);
        first.point().unwrap();
        let first = all.len() - first.remaining().len() - point_start;
        rows.as_mut_slice()[count] = 1;
        rows.as_mut_slice()[count + 2] = first as u32;
        rows.truncate(point_start + first);
        let forged = result::read(Directory { count: 1, words: rows.as_slice() }, 0).unwrap();
        let nearest = forged.nearest.unwrap();
        nearest.validate_records(TOKEN).unwrap();
        assert_eq!(nearest.point_count(), 1);
    }, || panic!("未完整保留真正并列，不能提交"));
    assert_eq!(lost.err().unwrap().code, ErrorCode::CandidateRejected);
    assert_closed(&ledger);

    let wrong = distance_to_published_region(&foreign, &q, TOKEN, 0).unwrap();
    let wrong = wrong.words.as_slice();
    let ledger = admission(&source, &q, Target::Material, TOKEN, 0, WORKING_SET_LIMIT).unwrap();
    let error = execute(&source, &q, &ledger, Target::Material, TOKEN, true, |rows| {
        rows.as_mut_slice()[..wrong.len()].copy_from_slice(wrong);
        rows.truncate(wrong.len());
    }, || panic!("错误源的结果不能提交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::CandidateRejected);
    assert_closed(&ledger);
}

#[test]
fn distance_budget_borrowed_token_exact_limit_and_commit_cancel() {
    let source = publish_integer_contours(&[&rectangle(0, 4)], None, TOKEN, 0).unwrap();
    let q = [p(-3, 1), p(1, 0), p(9, 0)];
    let answer = distance_to_published_region(&source, &q, TOKEN, 0).unwrap();
    assert_eq!(answer.len(), 3);
    let cost = answer.cost();
    assert_eq!(cost.indexed_queries, 2);
    let expected_borrowed = source.borrowed_bytes().unwrap() + size_of_val(&q) as u64
        + size_of::<CancellationState>() as u64;
    assert_eq!(cost.borrowed_bytes, expected_borrowed);

    let insufficient = admission(&source, &q, Target::Material, TOKEN, 0, cost.peak_controlled_bytes - 1).unwrap();
    let fail = execute(&source, &q, &insufficient, Target::Material, TOKEN, true, |_| {}, || panic!("超预算不得提交"));
    assert_eq!(fail.err().unwrap().code, ErrorCode::BudgetExceeded);
    assert_closed(&insufficient);

    let exact = admission(&source, &q, Target::Material, TOKEN, 0, cost.peak_controlled_bytes).unwrap();
    let exact_answer = execute(&source, &q, &exact, Target::Material, TOKEN, true, |_| {}, || {}).unwrap();
    assert_eq!(answer.words.as_slice(), exact_answer.words.as_slice());
    assert_eq!(exact.snapshot().state, LedgerState::ClosedWithResult);

    let state = CancellationState::new();
    let cancel = state.token();
    let ledger = admission(&source, &q, Target::Material, cancel, 0, WORKING_SET_LIMIT).unwrap();
    let canceled = execute(&source, &q, &ledger, Target::Material, cancel, true, |_| {}, || {
        let before = ledger.snapshot();
        assert_eq!(before.pending, 0);
        assert_eq!(before.used - before.exit, cost.result_allocation_bytes);
        state.request_cancel();
    }).err().unwrap();
    assert_eq!((canceled.code, canceled.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    assert_closed(&ledger);
}

#[test]
fn exterior_distance_indexed_batch_keeps_ties_and_matches_full_scan() {
    let source = publish_integer_contours(&[
        &rectangle(-122, -121), &rectangle(-5, -4), &rectangle(4, 5), &rectangle(120, 121),
    ], None, TOKEN, 0).unwrap();
    let q = [p(0, 0), p(0, 0), p(4, 0), p(20, 1)];
    let indexed = distance_to_published_region(&source, &q, TOKEN, 0).unwrap();
    let ledger = admission(&source, &q, Target::Material, TOKEN, 0, WORKING_SET_LIMIT).unwrap();
    let full = execute(&source, &q, &ledger, Target::Material, TOKEN, false, |_| {}, || {}).unwrap();
    assert_eq!(indexed.words.as_slice(), full.words.as_slice());
    assert_eq!(indexed.cost().indexed_queries, 3);
    assert_eq!(indexed.get(0).unwrap().nearest.unwrap().point_count(), 2);
    assert!(indexed.cost().evaluated_edges < full.cost().evaluated_edges);
    assert!(indexed.cost().checked_edges >= indexed.cost().evaluated_edges);
    let single = distance_to_published_region(&source, &q[..1], TOKEN, 0).unwrap();
    assert_eq!(single.cost().indexed_queries, 0);
    assert_eq!(single.cost().evaluated_edges, source.edge_count());
    let zero = distance_to_published_region(&source, &[q[2]; 2], TOKEN, 0).unwrap();
    assert_eq!((zero.cost().indexed_queries, zero.cost().evaluated_edges, zero.cost().checked_edges), (0, 0, 0));
}

#[test]
fn distance_local_hole_keeps_all_island_boundaries_and_matches_full_scan() {
    use cosmos_intersection::ArcDirection::Clockwise;
    let arc = |start, end| DirectedFragment::Arc { start, end, center: [0, 0], direction: Clockwise };
    let ring = [arc([-8, 0], [8, 0]), arc([8, 0], [-8, 0])];
    let corners = [[-10,-10], [10,-10], [10,10], [-10,10]];
    let shell: [_; 4] = core::array::from_fn(|i| DirectedFragment::Segment { start: corners[i], end: corners[(i+1)%4] });
    let source = publish_integer_contours(&[&shell, &ring, &rectangle(-4, -3), &rectangle(3, 4)], None, TOKEN, 0)
        .unwrap();
    let q = [p(0, 0), p(1, 3), p(0, 8), p(7, 7), p(0, 11)];
    let local = distance_to_published_region(&source, &q, TOKEN, 0).unwrap();
    let ledger = admission(&source, &q, Target::Material, TOKEN, 0, WORKING_SET_LIMIT).unwrap();
    let full = execute(&source, &q, &ledger, Target::Material, TOKEN, false, |_| {}, || {}).unwrap();
    assert_eq!(local.words.as_slice(), full.words.as_slice());
    assert_eq!(local.cost().localized_queries, 2);
    assert_eq!(local.get(0).unwrap().nearest.unwrap().point_count(), 2);
    assert!(full.cost().evaluated_edges > local.cost().evaluated_edges);
}


#[test]
fn boundary_distance_rejects_material_zero_and_respects_budget_and_cancel() {
    use cosmos_intersection::ArcDirection::Clockwise;
    let arc = |start, end| DirectedFragment::Arc { start, end, center: [2, 0], direction: Clockwise };
    let hole = [arc([1, 0], [3, 0]), arc([3, 0], [1, 0])];
    let source = publish_integer_contours(&[&rectangle(0, 8), &hole], None, TOKEN, 0).unwrap();
    let q = [p(4, 0), p(2, 2)];
    let good = distance_to_published_boundary(&source, &q, TOKEN, 0).unwrap();
    assert_eq!(good.cost().indexed_queries, 2);
    let material = distance_to_published_region(&source, &q, TOKEN, 0).unwrap();
    let wrong = material.words.as_slice();
    let ledger = admission(&source, &q, Target::Boundary, TOKEN, 0, WORKING_SET_LIMIT).unwrap();
    let error = execute(&source, &q, &ledger, Target::Boundary, TOKEN, true, |rows| {
        rows.as_mut_slice()[..wrong.len()].copy_from_slice(wrong);
        rows.truncate(wrong.len());
    }, || panic!("材料内的伪造边界零距不能提交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::CandidateRejected);
    assert_closed(&ledger);
    let limit = good.cost().peak_controlled_bytes;
    let tight = admission(&source, &q, Target::Boundary, TOKEN, 0, limit - 1).unwrap();
    let error = execute(&source, &q, &tight, Target::Boundary, TOKEN, true, |_| {}, || panic!("超预算不得提交"))
        .err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    assert_closed(&tight);
    let exact = admission(&source, &q, Target::Boundary, TOKEN, 0, limit).unwrap();
    let got = execute(&source, &q, &exact, Target::Boundary, TOKEN, true, |_| {}, || {}).unwrap();
    assert_eq!(got.words.as_slice(), good.words.as_slice());

    let state = CancellationState::new();
    let cancel = state.token();
    let ledger = admission(&source, &q, Target::Boundary, cancel, 0, WORKING_SET_LIMIT).unwrap();
    let error = execute(&source, &q, &ledger, Target::Boundary, cancel, true, |_| {}, || state.request_cancel())
        .err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    assert_closed(&ledger);
}
