use super::{WORKING_SET_LIMIT, borrowed_bytes, control, coverage, intersect_published_supports, operation::Operation::Intersection, run};
use crate::{
    PublishedSupport, SupportCarrier, SupportPoint,
    event_merge_support::{arc, fragments, line, line_points, r, overlap::segment::q},
    intersection_dimension_published_supports, SupportIntersectionDimension,
    support_intersection::tests::publish,
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::{
    ArcDirection::{Clockwise as CW, Counterclockwise as CCW}, ContourClosure,
};
use cosmos_numeric::{IntegerSign, QuadraticBranch};
use cosmos_runtime::{LedgerState, ResourceLedger};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn regular_intersection_drops_isolated_points_and_unused_branch() {
    let horizontal = line([0, 1, 0], [-3, 0], [3, 0]);
    let branch = line([1, 0, 0], [0, 0], [0, 2]);
    let cross = line([1, 0, -2], [2, -1], [2, 1]);
    let a = publish([horizontal, branch]);
    let b = publish([line([0, 1, 0], [-2, 0], [1, 0]), cross]);
    let hit = intersect_published_supports(&a, &b, TOKEN).unwrap();
    assert_eq!((hit.edge_count(), hit.point_count()), (1, 2));
    assert_eq!(edge_endpoints(&hit, 0), [[-2, 0], [1, 0]]);
    assert_derived_sources(&hit, 2);

    let shared_branch = intersect_published_supports(&a, &publish([horizontal, branch]), TOKEN).unwrap();
    assert_eq!((shared_branch.edge_count(), shared_branch.point_count()), (3, 4));
    let junction = (0..shared_branch.point_count())
        .find(|&point| integer_point(shared_branch.point(point).unwrap()) == [0, 0]).unwrap();
    assert!((0..shared_branch.edge_count())
        .all(|edge| shared_branch.edge(edge).unwrap().endpoints.contains(&junction)));

    let point_only = publish([line([0, 1, 0], [3, 0], [4, 0]), cross]);
    assert_eq!(
        intersection_dimension_published_supports(&a, &point_only, TOKEN).unwrap(),
        SupportIntersectionDimension::PointsOnly,
    );
    let empty_input = publish([]);
    for other in [&point_only, &empty_input] {
        let empty = intersect_published_supports(&a, other, TOKEN).unwrap();
        assert_eq!((empty.edge_count(), empty.point_count()), (0, 0));
        assert_derived_sources(&empty, 0);
    }
}

#[test]
fn regular_intersection_keeps_both_nonzero_same_circle_components() {
    let a = publish([arc([0, 0, 1], [1, 0], [0, -1], CCW)]);
    let b = publish([arc([0, 0, 1], [0, 1], [-1, 0], CW)]);
    assert_eq!((a.edge_count(), b.edge_count()), (1, 1));
    for (first, second) in [(&a, &b), (&b, &a)] {
        let hit = intersect_published_supports(first, second, TOKEN).unwrap();
        assert_eq!((hit.edge_count(), hit.point_count()), (2, 4));
        assert_derived_sources(&hit, 2);
        let mut endpoints = [edge_endpoints(&hit, 0), edge_endpoints(&hit, 1)];
        endpoints.sort();
        assert_eq!(endpoints, [[[-1, 0], [0, -1]], [[1, 0], [0, 1]]]);
        assert!((0..2).all(|edge| matches!(hit.edge(edge).unwrap().carrier, SupportCarrier::Circle { .. })));
    }

    let upper = publish([arc([0, 0, 1], [1, 0], [-1, 0], CCW)]);
    let lower = publish([arc([0, 0, 1], [-1, 0], [1, 0], CCW)]);
    let empty = intersect_published_supports(&upper, &lower, TOKEN).unwrap();
    assert_eq!((empty.edge_count(), empty.point_count()), (0, 0));
}

#[test]
fn regular_intersection_keeps_wrap_arc_after_inputs_drop() {
    let hit = {
        let a = publish([arc([0, 0, 4], [0, -2], [-2, 0], CCW)]);
        let b = publish([arc([0, 0, 4], [0, 2], [0, -2], CW)]);
        intersect_published_supports(&a, &b, TOKEN).unwrap()
    };
    assert_eq!((hit.edge_count(), hit.point_count()), (1, 2));
    assert_eq!(edge_endpoints(&hit, 0), [[0, -2], [0, 2]]);
    for (clip, expected) in [
        (line([0, 1, 0], [1, 0], [3, 0]), SupportIntersectionDimension::PointsOnly),
        (line([0, 1, 0], [-3, 0], [-1, 0]), SupportIntersectionDimension::Empty),
    ] {
        assert_eq!(intersection_dimension_published_supports(&hit, &publish([clip]), TOKEN).unwrap(), expected);
    }
}

#[test]
fn regular_intersection_keeps_a_quadratic_endpoint_and_its_closed_membership() {
    let x_one = [(1, 1), (0, 1), (-1, 1)];
    let at = |y| [r(1, 1), y];
    let root = at(q((0, 1), true, (3, 1)));
    let touch = publish([line_points(x_one, root, at(r(2, 1)))]);
    let hit = {
        let a = publish([line_points(x_one, at(r(0, 1)), root)]);
        let b = publish([line_points(x_one, at(r(5, 3)), at(r(2, 1)))]);
        intersect_published_supports(&a, &b, TOKEN).unwrap()
    };
    assert_eq!((hit.edge_count(), hit.point_count()), (1, 2));
    let top = hit.point(1).unwrap().0[1];
    let (branch, value) = top.radical().unwrap();
    assert!(matches!(branch, QuadraticBranch::Positive));
    assert_eq!((value.numerator_limbs(), value.denominator_limbs()), (&[3][..], &[1][..]));
    assert_eq!(intersection_dimension_published_supports(&hit, &touch, TOKEN).unwrap(), SupportIntersectionDimension::PointsOnly);
}

#[test]
fn independent_coverage_rejects_missing_duplicate_and_complement_arcs() {
    let ledger = ResourceLedger::new(0, 0, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    fragments([
        arc([0, 0, 1], [0, -1], [-1, 0], CCW),
        arc([0, 0, 1], [0, -1], [0, 1], CCW),
        arc([0, 0, 1], [0, 1], [0, -1], CCW),
        arc([0, 0, 1], [0, 1], [0, -1], CW),
    ], |[a, expected, complement, wrong_direction]| {
        coverage::verify(Intersection, [&[a], &[expected], &[expected]], [1, 1], &ledger, TOKEN).unwrap();
        for selected in [&[][..], &[expected, expected], &[complement], &[wrong_direction]] {
            let error = coverage::verify(Intersection, [&[a], &[expected], selected], [1, 1], &ledger, TOKEN).unwrap_err();
            assert_eq!(error.code, ErrorCode::CandidateRejected);
            assert_eq!((ledger.snapshot().used, ledger.snapshot().pending), (0, 0));
        }
    });
    fragments([
        arc([0, 0, 1], [1, 0], [0, -1], CCW),
        arc([0, 0, 1], [-1, 0], [0, 1], CCW),
        arc([0, 0, 1], [1, 0], [0, 1], CCW),
        arc([0, 0, 1], [-1, 0], [0, -1], CCW),
    ], |[a, b, first, second]| {
        coverage::verify(Intersection, [&[a], &[b], &[first, second]], [1, 1], &ledger, TOKEN).unwrap();
        for remaining in [first, second] {
            let error = coverage::verify(Intersection, [&[a], &[b], &[remaining]], [1, 1], &ledger, TOKEN).unwrap_err();
            assert_eq!(error.code, ErrorCode::CandidateRejected);
        }
    });
    ledger.seal().unwrap();
}

#[test]
fn regular_intersection_alias_rebuilds_open_sources() {
    let original = publish([
        line([0, 1, 0], [0, 0], [3, 0]),
        line([0, 1, 0], [3, 0], [0, 0]),
    ]);
    let other = publish([line([0, 1, 0], [0, 0], [3, 0])]);
    assert_eq!((original.edge_count(), original.source_count()), (1, 2));
    assert_eq!(borrowed_bytes(&original, &original).unwrap(), original.borrowed_bytes().unwrap());
    for second in [&original, &other] {
        let hit = intersect_published_supports(&original, second, TOKEN).unwrap();
        assert_eq!((hit.edge_count(), hit.point_count()), (1, 2));
        assert_derived_sources(&hit, 1);
        assert_eq!(edge_endpoints(&hit, 0), [[0, 0], [3, 0]]);
    }
}

#[test]
fn regular_intersection_covers_peak_and_releases_at_final_cancel() {
    let a = publish([line([0, 1, 0], [0, 0], [4, 0])]);
    let b = publish([line([0, -2, 0], [7, 0], [2, 0])]);
    let borrowed = borrowed_bytes(&a, &b).unwrap();
    let exit = control::control_bytes(Intersection).unwrap();
    let ledger = |limit| ResourceLedger::new(borrowed, exit, limit, limit).unwrap();
    let success = ledger(WORKING_SET_LIMIT);
    let output = run(Intersection, [&a, &b], &success, TOKEN, || {}).unwrap();
    assert_eq!(output.edge_count(), 1);
    let finished = success.snapshot();
    assert_eq!((finished.state, finished.pending), (LedgerState::ClosedWithResult, 0));
    assert!(finished.high_water > borrowed + finished.used && finished.used > exit);
    let tight = ledger(finished.high_water - 1);
    let failed = run(Intersection, [&a, &b], &tight, TOKEN, || panic!("超额不可提交")).err().unwrap();
    assert_eq!(failed.code, ErrorCode::BudgetExceeded);

    let cancel = CancellationState::new();
    let cancelled = ledger(WORKING_SET_LIMIT);
    let failed = run(Intersection, [&a, &b], &cancelled, cancel.token(), || {
        let prepared = cancelled.snapshot();
        assert_eq!((prepared.state, prepared.used, prepared.pending), (LedgerState::Open, finished.used, 0));
        assert_eq!(prepared.borrowed, borrowed);
        cancel.request_cancel();
    }).err().unwrap();
    assert_eq!(failed.code, ErrorCode::Cancelled);
    for ledger in [&tight, &cancelled] {
        let end = ledger.snapshot();
        assert_eq!((end.state, end.used, end.pending, end.borrowed), (LedgerState::Sealed, exit, 0, borrowed));
        assert!(end.high_water > borrowed + exit);
    }
    let empty = publish([]);
    assert_eq!(
        intersect_published_supports(&empty, &empty, cancel.token()).err().unwrap().code,
        ErrorCode::Cancelled,
    );
}

pub(super) fn assert_derived_sources(hit: &PublishedSupport, count: usize) {
    assert_eq!((hit.source_count(), hit.contour_count()), (count, count));
    for index in 0..count {
        let source = hit.source(index).unwrap();
        assert_eq!(source.closure, ContourClosure::Open);
        assert_eq!((source.contour, source.fragment, source.previous, source.next), (index, 0, None, None));
    }
}

pub(super) fn edge_endpoints(hit: &PublishedSupport, edge: usize) -> [[i32; 2]; 2] {
    hit.edge(edge).unwrap().endpoints.map(|i| integer_point(hit.point(i).unwrap()))
}

pub(super) fn integer_point(point: SupportPoint<'_>) -> [i32; 2] {
    point.0.map(|coord| {
        assert!(coord.radical().is_none());
        let value = coord.center();
        assert_eq!(value.denominator_limbs(), [1]);
        match (value.sign(), value.numerator_limbs()) {
            (IntegerSign::Zero, []) => 0,
            (IntegerSign::Positive, &[word]) => i32::try_from(word).unwrap(),
            (IntegerSign::Negative, &[word]) => -i32::try_from(word).unwrap(),
            _ => panic!("此夹具坐标应为小整数"),
        }
    })
}
