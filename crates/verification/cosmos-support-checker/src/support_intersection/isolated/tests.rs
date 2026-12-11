use super::{WORKING_SET_LIMIT, borrowed_bytes, control::control_bytes, isolated_contacts_published_supports, run};
use crate::{
    SupportRational,
    event_merge_support::{arc, line, line_points, r},
    support_intersection::tests::publish,
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::ArcDirection::{Clockwise as CW, Counterclockwise as CCW};
use cosmos_numeric::{IntegerSign, QuadraticBranch};
use cosmos_runtime::{LedgerState, ResourceLedger};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn common_curve_excludes_its_crossings_and_retains_isolated_contact() {
    let a = publish([line([0, 1, 0], [0, 0], [12, 0])]);
    let b = publish([
        line([0, 1, 0], [4, 0], [8, 0]),
        line([1, 0, -2], [2, -1], [2, 1]),
        line([1, -1, -2], [1, -1], [3, 1]),
        line([1, 0, -4], [4, -1], [4, 1]),
        line([1, 0, -6], [6, -1], [6, 1]),
    ]);
    for (first, second) in [(&a, &b), (&b, &a)] {
        let result = isolated_contacts_published_supports(first, second, TOKEN).unwrap();
        assert_eq!(result.point_count(), 1);
        let [x, y] = result.point(0).unwrap().0;
        assert_rational(x.center(), 2, 1);
        assert_rational(y.center(), 0, 1);
        assert!(x.radical().is_none() && y.radical().is_none());
        assert!(result.point(1).is_none());
    }
}

#[test]
fn collinear_join_complementary_arcs_and_tangency_keep_isolated_vertices() {
    // 正则并集可以合并此同线接头，普通交仍须保留它。
    let left = publish([line([0, 1, 0], [0, 0], [1, 0])]);
    let right = publish([line([0, 1, 0], [1, 0], [2, 0])]);
    let join = isolated_contacts_published_supports(&left, &right, TOKEN).unwrap();
    assert_eq!(join.point_count(), 1);
    let [px, py] = join.point(0).unwrap().0;
    assert_rational(px.center(), 1, 1);
    assert_rational(py.center(), 0, 1);
    assert!(px.radical().is_none() && py.radical().is_none());

    let upper = publish([arc([0, 0, 4], [2, 0], [-2, 0], CCW)]);
    let lower = publish([arc([0, 0, 4], [-2, 0], [2, 0], CCW)]);
    let ends = isolated_contacts_published_supports(&upper, &lower, TOKEN).unwrap();
    assert_eq!(ends.point_count(), 2);
    for (i, x) in [-2, 2].into_iter().enumerate() {
        let [px, py] = ends.point(i).unwrap().0;
        assert_rational(px.center(), x, 1);
        assert_rational(py.center(), 0, 1);
        assert!(px.radical().is_none() && py.radical().is_none());
    }

    let tangent = publish([line([0, 1, -2], [-1, 2], [1, 2])]);
    let result = isolated_contacts_published_supports(&upper, &tangent, TOKEN).unwrap();
    assert_eq!(result.point_count(), 1);
    let [px, py] = result.point(0).unwrap().0;
    assert_rational(px.center(), 0, 1);
    assert_rational(py.center(), 2, 1);
    assert!(px.radical().is_none() && py.radical().is_none());

    let long = publish([arc([0, 0, 4], [2, 0], [0, -2], CCW)]);
    let lower_reversed = publish([arc([0, 0, 4], [2, 0], [-2, 0], CW)]);
    let result = isolated_contacts_published_supports(&long, &lower_reversed, TOKEN).unwrap();
    assert_eq!(result.point_count(), 1);
    let [px, py] = result.point(0).unwrap().0;
    assert_rational(px.center(), 2, 1);
    assert_rational(py.center(), 0, 1);
    assert!(px.radical().is_none() && py.radical().is_none());
}

#[test]
fn frozen_result_retains_sorted_rational_and_quadratic_coordinates() {
    let results = {
        let a = publish([
            arc([0, 0, 4], [2, 0], [-2, 0], CCW),
            line([1, 0, -5], [5, 1], [5, 2]),
        ]);
        let b = publish([
            line([0, 1, -1], [-2, 1], [2, 1]),
            line_points([(0, 1), (2, 1), (-3, 1)], [r(4, 1), r(3, 2)], [r(6, 1), r(3, 2)]),
        ]);
        [
            isolated_contacts_published_supports(&a, &b, TOKEN).unwrap(),
            isolated_contacts_published_supports(&b, &a, TOKEN).unwrap(),
        ]
    };
    for result in results {
        assert_eq!(result.point_count(), 3);
        for index in 0..2 {
            let [x, y] = result.point(index).unwrap().0;
            assert_rational(x.center(), 0, 1);
            let (branch, radicand) = x.radical().unwrap();
            assert!(matches!((index, branch), (0, QuadraticBranch::Negative) | (1, QuadraticBranch::Positive)));
            assert_rational(radicand, 3, 1);
            assert_rational(y.center(), 1, 1);
            assert!(y.radical().is_none());
        }
        let [x, y] = result.point(2).unwrap().0;
        assert_rational(x.center(), 5, 1);
        assert_rational(y.center(), 3, 2);
        assert!(x.radical().is_none() && y.radical().is_none());
        assert!(result.point(3).is_none());
    }
}

#[test]
fn empty_alias_budget_and_cancel_preserve_the_publication_contract() {
    let empty = publish([]);
    let a = publish([line([0, 1, 0], [0, 0], [4, 0])]);
    let b = publish([line([1, 0, -2], [2, -1], [2, 1])]);
    let overlap = publish([line([0, 1, 0], [2, 0], [6, 0])]);
    for (left, right) in [(&empty, &a), (&a, &empty), (&a, &a), (&a, &overlap)] {
        let result = isolated_contacts_published_supports(left, right, TOKEN).unwrap();
        assert_eq!(result.point_count(), 0);
        assert!(result.point(0).is_none());
    }

    let borrowed = borrowed_bytes(&a, &b).unwrap();
    let fixed = control_bytes().unwrap();
    let ledger = |limit| ResourceLedger::new(borrowed, fixed, limit, limit).unwrap();
    let success = ledger(WORKING_SET_LIMIT);
    assert_eq!(run([&a, &b], &success, TOKEN, || {}).unwrap().point_count(), 1);
    let finished = success.snapshot();
    assert_eq!((finished.state, finished.pending), (LedgerState::ClosedWithResult, 0));
    assert!(finished.high_water > borrowed + finished.used && finished.used > fixed);
    let tight = ledger(finished.high_water - 1);
    let error = run([&a, &b], &tight, TOKEN, || panic!("超额不可提交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);

    let cancel = CancellationState::new();
    let cancelled = ledger(WORKING_SET_LIMIT);
    let error = run([&a, &b], &cancelled, cancel.token(), || {
        let prepared = cancelled.snapshot();
        assert_eq!((prepared.state, prepared.used, prepared.pending), (LedgerState::Open, finished.used, 0));
        assert_eq!(prepared.borrowed, borrowed);
        cancel.request_cancel();
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    for ledger in [&tight, &cancelled] {
        let end = ledger.snapshot();
        assert_eq!((end.state, end.used, end.pending, end.borrowed), (LedgerState::Sealed, fixed, 0, borrowed));
        assert!(end.high_water > borrowed + fixed);
    }
    let error = isolated_contacts_published_supports(&a, &a, cancel.token()).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
}

fn assert_rational(value: SupportRational<'_>, numerator: i32, denominator: u32) {
    assert!(matches!(
        (numerator.signum(), value.sign()),
        (-1, IntegerSign::Negative) | (0, IntegerSign::Zero) | (1, IntegerSign::Positive)
    ));
    assert_eq!(value.denominator_limbs(), &[denominator]);
    if numerator == 0 {
        assert!(value.numerator_limbs().is_empty());
    } else {
        assert_eq!(value.numerator_limbs(), &[numerator.unsigned_abs()]);
    }
}
