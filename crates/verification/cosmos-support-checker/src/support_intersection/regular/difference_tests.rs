use super::{
    WORKING_SET_LIMIT, borrowed_bytes, control, coverage, operation::Operation::Difference, run,
    tests::{assert_derived_sources, edge_endpoints},
};
use crate::{
    PublishedSupport, SupportCarrier, SupportIntersectionDimension::{Empty, PointsOnly},
    event_merge_support::{arc, fragments, line, line_points, overlap::segment::q, r},
    intersection_dimension_published_supports, subtract_published_supports,
    support_intersection::tests::publish,
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::ArcDirection::Counterclockwise as CCW;
use cosmos_numeric::QuadraticBranch;
use cosmos_runtime::{LedgerState, ResourceLedger};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();
const E: [i32; 2] = [1, 0];
const N: [i32; 2] = [0, 1];
const W: [i32; 2] = [-1, 0];
const S: [i32; 2] = [0, -1];

#[test]
fn symmetric_difference_keeps_both_exclusive_intervals() {
    use super::{apply, operation::Operation::SymmetricDifference};
    let a = publish([line([0, 1, 0], [0, 0], [5, 0])]);
    let b = publish([line([0, 1, 0], [2, 0], [7, 0])]);
    let expected = [[[0, 0], [2, 0]], [[5, 0], [7, 0]]];
    for inputs in [[&a, &b], [&b, &a]] {
        let result = apply(SymmetricDifference, inputs[0], inputs[1], TOKEN, 0).unwrap();
        assert_eq!(result.edge_count(), 2);
        assert_eq!([0, 1].map(|i| edge_endpoints(&result, i)), expected);
    }
}

#[test]
fn symmetric_difference_coverage_rejects_missing_side_and_retained_overlap() {
    use super::operation::Operation::SymmetricDifference;
    let base = |a, b| line([0, 1, 0], [a, 0], [b, 0]);
    let ledger = ResourceLedger::new(0, 0, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    fragments([base(0, 5), base(2, 7), base(0, 2), base(5, 7), base(2, 5)], |[a, b, left, right, shared]| {
        coverage::verify(SymmetricDifference, [&[a], &[b], &[left, right]], [1, 3], &ledger, TOKEN).unwrap();
        for selected in [&[left][..], &[left, shared, right], &[left, right, right]] {
            let error = coverage::verify(SymmetricDifference, [&[a], &[b], selected], [1, 3], &ledger, TOKEN).unwrap_err();
            assert_eq!(error.code, ErrorCode::CandidateRejected);
            assert_eq!((ledger.snapshot().used, ledger.snapshot().pending), (0, 0));
        }
    });
    ledger.seal().unwrap();
}

#[test]
fn regular_difference_keeps_the_closed_gaps_in_operand_order() {
    let a = publish([line([0, 1, 0], [0, 0], [6, 0])]);
    let b = publish([line([0, -2, 0], [4, 0], [2, 0])]);
    let result = subtract_published_supports(&a, &b, TOKEN).unwrap();
    assert_eq!((result.edge_count(), result.point_count()), (2, 4));
    assert_eq!(edge_endpoints(&result, 0), [[0, 0], [2, 0]]);
    assert_eq!(edge_endpoints(&result, 1), [[4, 0], [6, 0]]);
    assert_derived_sources(&result, 2);

    let reversed = subtract_published_supports(&b, &a, TOKEN).unwrap();
    assert_eq!((reversed.edge_count(), reversed.point_count()), (0, 0));
    assert_derived_sources(&reversed, 0);
}

#[test]
fn regular_difference_ignores_isolated_contacts_and_rebuilds_sources() {
    let horizontal = line([0, 1, 0], [0, 0], [6, 0]);
    let a = publish([horizontal, line([0, 1, 0], [6, 0], [0, 0])]);
    assert_eq!((a.edge_count(), a.source_count()), (1, 2));
    let contacts = publish([
        line([1, 0, -3], [3, -1], [3, 1]),
        line([0, 1, 0], [6, 0], [8, 0]),
    ]);
    let empty = publish([]);
    for b in [&contacts, &empty] {
        let result = subtract_published_supports(&a, b, TOKEN).unwrap();
        assert_eq!((result.edge_count(), result.point_count()), (1, 2));
        assert_eq!(edge_endpoints(&result, 0), [[0, 0], [6, 0]]);
        assert_derived_sources(&result, 1);
    }
    for first in [&a, &empty] {
        let result = subtract_published_supports(first, &a, TOKEN).unwrap();
        assert_eq!((result.edge_count(), result.point_count()), (0, 0));
        assert_derived_sources(&result, 0);
    }

    let long = publish([line([0, 1, 0], [0, 0], [12, 0])]);
    let cuts = publish([
        line([0, 1, 0], [2, 0], [4, 0]),
        line([0, 1, 0], [7, 0], [9, 0]),
        line([1, 0, -3], [3, 0], [3, 2]),
    ]);
    let result = subtract_published_supports(&long, &cuts, TOKEN).unwrap();
    assert_eq!((result.edge_count(), result.point_count()), (3, 6));
    assert_eq!(
        [0, 1, 2].map(|i| edge_endpoints(&result, i)),
        [[[0, 0], [2, 0]], [[4, 0], [7, 0]], [[9, 0], [12, 0]]],
    );
    assert_derived_sources(&result, 3);
}

#[test]
fn regular_difference_orders_circular_cuts_from_the_actual_start() {
    let unit = |start, end| arc([0, 0, 1], start, end, CCW);
    let a = publish([unit(E, S)]);
    let b = publish([unit(W, N)]);
    for (first, second, expected) in [(&a, &b, [N, W]), (&b, &a, [S, E])] {
        assert_one_arc(&subtract_published_supports(first, second, TOKEN).unwrap(), expected);
    }

    let west_to_south = publish([unit(W, S)]);
    let around_cut = subtract_published_supports(&b, &west_to_south, TOKEN).unwrap();
    assert_one_arc(&around_cut, [S, N]);
    let east = publish([line([0, 1, 0], [1, 0], [2, 0])]);
    let west = publish([line([0, 1, 0], [-2, 0], [-1, 0])]);
    assert_eq!(intersection_dimension_published_supports(&around_cut, &east, TOKEN).unwrap(), PointsOnly);
    assert_eq!(intersection_dimension_published_supports(&around_cut, &west, TOKEN).unwrap(), Empty);
    assert_one_arc(&subtract_published_supports(&b, &around_cut, TOKEN).unwrap(), [W, S]);

    let upper = publish([unit(E, W)]);
    let lower = publish([unit(W, E)]);
    assert_one_arc(&subtract_published_supports(&upper, &lower, TOKEN).unwrap(), [E, W]);

    let full = publish([unit(E, W), unit(W, E)]);
    let cuts = publish([unit(E, N), unit(W, S)]);
    let rest = subtract_published_supports(&full, &cuts, TOKEN).unwrap();
    assert_eq!((rest.edge_count(), rest.point_count()), (2, 4));
    let mut endpoints = [0, 1].map(|i| edge_endpoints(&rest, i));
    endpoints.sort();
    assert_eq!(endpoints, [[S, E], [N, W]]);
    assert_derived_sources(&rest, 2);
    let covered_by = publish([unit(N, S), unit(S, N)]);
    let empty = subtract_published_supports(&full, &covered_by, TOKEN).unwrap();
    assert_eq!((empty.edge_count(), empty.point_count()), (0, 0));
}

#[test]
fn regular_difference_owns_a_quadratic_cut_after_inputs_drop() {
    let x_one = [(1, 1), (0, 1), (-1, 1)];
    let at = |y| [r(1, 1), y];
    let root = at(q((0, 1), true, (3, 1)));
    let result = {
        let a = publish([line_points(x_one, at(r(0, 1)), at(r(2, 1)))]);
        let b = publish([line_points(x_one, root, at(r(3, 1)))]);
        subtract_published_supports(&a, &b, TOKEN).unwrap()
    };
    assert_eq!((result.edge_count(), result.point_count()), (1, 2));
    let (branch, radicand) = result.point(1).unwrap().0[1].radical().unwrap();
    assert!(matches!(branch, QuadraticBranch::Positive));
    assert_eq!((radicand.numerator_limbs(), radicand.denominator_limbs()), (&[3][..], &[1][..]));
    let touch = publish([line_points(x_one, root, at(r(2, 1)))]);
    let gap = publish([line_points(x_one, at(r(7, 4)), at(r(2, 1)))]);
    assert_eq!(intersection_dimension_published_supports(&result, &touch, TOKEN).unwrap(), PointsOnly);
    assert_eq!(intersection_dimension_published_supports(&result, &gap, TOKEN).unwrap(), Empty);
    let reused = subtract_published_supports(&result, &touch, TOKEN).unwrap();
    assert_eq!(reused.point(1).unwrap().0[1].radical().unwrap().1.numerator_limbs(), [3]);
}

#[test]
fn regular_difference_independent_coverage_rejects_wrong_membership() {
    let ledger = ResourceLedger::new(0, 0, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let unit = |start, end| arc([0, 0, 1], start, end, CCW);
    fragments([unit(W, N), unit(W, S), unit(S, N), unit(N, S)], |[a, b, expected, complement]| {
        coverage::verify(Difference, [&[a], &[b], &[expected]], [1, 1], &ledger, TOKEN).unwrap();
        for selected in [&[][..], &[expected, expected], &[complement], &[a]] {
            let error = coverage::verify(Difference, [&[a], &[b], selected], [1, 1], &ledger, TOKEN).unwrap_err();
            assert_eq!(error.code, ErrorCode::CandidateRejected);
            assert_eq!((ledger.snapshot().used, ledger.snapshot().pending), (0, 0));
        }
    });
    ledger.seal().unwrap();
}

#[test]
fn regular_difference_releases_all_temporary_storage_at_budget_failure_and_cancel() {
    let a = publish([line([0, 1, 0], [0, 0], [6, 0])]);
    let b = publish([line([0, 1, 0], [2, 0], [4, 0])]);
    let borrowed = borrowed_bytes(&a, &b).unwrap();
    let exit = control::control_bytes(Difference).unwrap();
    let ledger = |limit| ResourceLedger::new(borrowed, exit, limit, limit).unwrap();

    let success = ledger(WORKING_SET_LIMIT);
    let result = run(Difference, [&a, &b], &success, TOKEN, || {}).unwrap();
    assert_eq!(result.edge_count(), 2);
    let finished = success.snapshot();
    assert_eq!((finished.state, finished.pending), (LedgerState::ClosedWithResult, 0));
    assert!(finished.high_water > borrowed + finished.used && finished.used > exit);

    let tight = ledger(finished.high_water - 1);
    let error = run(Difference, [&a, &b], &tight, TOKEN, || panic!("超额不可提交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);

    let cancel = CancellationState::new();
    let cancelled = ledger(WORKING_SET_LIMIT);
    let error = run(Difference, [&a, &b], &cancelled, cancel.token(), || {
        let prepared = cancelled.snapshot();
        assert_eq!((prepared.state, prepared.used, prepared.pending), (LedgerState::Open, finished.used, 0));
        assert_eq!(prepared.borrowed, borrowed);
        cancel.request_cancel();
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    for ledger in [&tight, &cancelled] {
        let end = ledger.snapshot();
        assert_eq!((end.state, end.used, end.pending, end.borrowed), (LedgerState::Sealed, exit, 0, borrowed));
        assert!(end.high_water > borrowed + exit);
    }
    assert_eq!(subtract_published_supports(&a, &a, cancel.token()).err().unwrap().code, ErrorCode::Cancelled);
}

fn assert_one_arc(result: &PublishedSupport, endpoints: [[i32; 2]; 2]) {
    assert_eq!((result.edge_count(), result.point_count()), (1, 2));
    assert!(matches!(result.edge(0).unwrap().carrier, SupportCarrier::Circle { .. }));
    assert_eq!(edge_endpoints(result, 0), endpoints);
    assert_derived_sources(result, 1);
}
