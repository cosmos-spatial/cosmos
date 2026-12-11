use super::{SupportIntersectionDimension::*, intersection_dimension_published_supports,
    control::control_bytes, query::{WORKING_SET_LIMIT, borrowed_bytes, run}};
use crate::{PublishedSupport, event_merge_support::{Spec, arc, fragments, line, line_points, r,
    overlap::segment::q}, publish_raw_support};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::{ArcDirection::{Clockwise as CW, Counterclockwise as CCW}, ContourClosure::Open, ContourInput};
use cosmos_runtime::{LedgerState, ResourceLedger};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

pub(super) fn publish<const N: usize>(specs: [Spec; N]) -> PublishedSupport {
    fragments(specs, |pieces| {
        let contours = pieces.each_ref().map(|piece| ContourInput {
            fragments: core::slice::from_ref(piece),
            closure: Open,
        });
        publish_raw_support(&contours, TOKEN).unwrap()
    })
}

#[test]
fn regular_intersection_keeps_the_closed_common_line() {
    let a = publish([line([0, 1, 0], [0, 0], [4, 0])]);
    let b = publish([line([0, -2, 0], [7, 0], [2, 0])]);
    let hit = super::intersect_published_supports(&a, &b, TOKEN).unwrap();
    assert_eq!((hit.edge_count(), hit.point_count()), (1, 2));
    let endpoints = hit.edge(0).unwrap().endpoints.map(|point| hit.point(point).unwrap());
    assert_eq!(endpoints.map(|p| p.0[0].center().numerator_limbs()), [&[2][..], &[4][..]]);
}

fn assert_dimension(a: &PublishedSupport, b: &PublishedSupport, expected: super::SupportIntersectionDimension) {
    assert_eq!(intersection_dimension_published_supports(a, b, TOKEN).unwrap(), expected);
    assert_eq!(intersection_dimension_published_supports(b, a, TOKEN).unwrap(), expected);
}

#[test]
fn point_does_not_mask_later_common_curve() {
    let a = publish([line([0, 1, 0], [0, 0], [12, 0])]);
    let cross = line([1, 0, -2], [2, -1], [2, 1]);
    assert_dimension(&a, &publish([cross]), PointsOnly);
    let overlap = line([0, 1, 0], [7, 0], [9, 0]);
    assert_dimension(&a, &publish([cross, overlap]), Curve);
    let later = line([1, 0, -11], [11, -1], [11, 1]);
    assert_dimension(&a, &publish([later, overlap]), Curve);
}

#[test]
fn only_cross_operand_hits_count_and_closed_endpoints_are_included() {
    let self_crossing = publish([
        line([0, 1, 0], [-2, 0], [2, 0]),
        line([1, 0, 0], [0, -2], [0, 2]),
    ]);
    assert_eq!(self_crossing.edge_count(), 4);
    let away = publish([line([1, 0, -5], [5, -1], [5, 1])]);
    assert_dimension(&self_crossing, &away, Empty);

    // 两条平行斜线的闭盒相交，只有将右线移到 (3,3) 才有公共端点。
    let first = publish([line([1, -1, 0], [0, 0], [3, 3])]);
    let parallel = publish([line([1, -1, 2], [0, 2], [1, 3])]);
    assert_dimension(&first, &parallel, Empty);
    let corner = publish([line([1, -1, 0], [3, 3], [4, 4])]);
    assert_dimension(&first, &corner, PointsOnly);
}

#[test]
fn circular_tangency_and_disconnected_same_circle_components() {
    let upper = publish([arc([0, 0, 4], [2, 0], [-2, 0], CCW)]);
    let tangent = publish([line([0, 1, -2], [-1, 2], [1, 2])]);
    assert_dimension(&upper, &tangent, PointsOnly);
    let lower = publish([arc([0, 0, 4], [-2, 0], [2, 0], CCW)]);
    assert_dimension(&upper, &lower, PointsOnly);

    // 右点至下点逆时针与右点至左点顺时针交于右点以及左点至下点的整段弧。
    let long = publish([arc([0, 0, 1], [1, 0], [0, -1], CCW)]);
    let lower_half = publish([arc([0, 0, 1], [1, 0], [-1, 0], CW)]);
    assert_eq!((long.edge_count(), lower_half.edge_count()), (1, 1));
    assert_dimension(&long, &lower_half, Curve);
}

#[test]
fn frozen_quadratic_endpoint_decides_gap_touch_and_overlap() {
    let x_one = [(1, 1), (0, 1), (-1, 1)];
    let exact = [r(1, 1), q((0, 1), true, (3, 1))];
    let upper = [r(1, 1), r(2, 1)];
    let a = publish([line_points(x_one, [r(1, 1), r(0, 1)], exact)]);
    assert!(a.point(1).unwrap().0[1].radical().is_some());
    // 5/3 < √3 < 7/4 由平方可知；输入的临时幅值已释放。
    let gap = publish([line_points(x_one, [r(1, 1), r(7, 4)], upper)]);
    let touch = publish([line_points(x_one, exact, upper)]);
    let overlap = publish([line_points(x_one, [r(1, 1), r(5, 3)], upper)]);
    assert_dimension(&a, &gap, Empty);
    assert_dimension(&a, &touch, PointsOnly);
    assert_dimension(&a, &overlap, Curve);
}

#[test]
fn empty_alias_budget_and_final_cancel_share_the_same_ledger_contract() {
    let empty = publish([]);
    let a = publish([line([0, 1, 0], [0, 0], [4, 0])]);
    let b = publish([line([0, 1, 0], [2, 0], [6, 0])]);
    assert_dimension(&empty, &a, Empty);
    assert_dimension(&empty, &empty, Empty);
    assert_dimension(&a, &a, Curve);

    let borrowed = borrowed_bytes(&a, &b).unwrap();
    let alias_bytes = borrowed_bytes(&a, &a).unwrap();
    assert_eq!(alias_bytes, a.borrowed_bytes().unwrap());
    assert_eq!(borrowed, alias_bytes + b.borrowed_bytes().unwrap());
    assert!(alias_bytes > 0);
    let fixed = control_bytes().unwrap();
    let alias = ResourceLedger::new(alias_bytes, fixed, alias_bytes + fixed, WORKING_SET_LIMIT).unwrap();
    assert_eq!(run([&a, &a], &alias, TOKEN, || {}).unwrap(), Curve);
    assert_eq!(alias.snapshot().high_water, alias_bytes + fixed);

    let ledger = |limit| ResourceLedger::new(borrowed, fixed, limit, limit).unwrap();
    let success = ledger(WORKING_SET_LIMIT);
    assert_eq!(run([&a, &b], &success, TOKEN, || {}).unwrap(), Curve);
    let peak = success.snapshot().high_water;
    assert!(peak > borrowed + fixed);
    let tight = ledger(peak - 1);
    let error = run([&a, &b], &tight, TOKEN, || panic!("失败时不能提交")).unwrap_err();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    assert!(tight.snapshot().high_water > borrowed + fixed);

    let cancel = CancellationState::new();
    let cancelled = ledger(WORKING_SET_LIMIT);
    let error = run([&a, &b], &cancelled, cancel.token(), || {
        let state = cancelled.snapshot();
        assert_eq!((state.state, state.used, state.pending), (LedgerState::Sealed, fixed, 0));
        cancel.request_cancel();
    }).unwrap_err();
    assert_eq!(error.code, ErrorCode::Cancelled);
    assert_eq!(intersection_dimension_published_supports(&empty, &empty, cancel.token()).unwrap_err().code,
        ErrorCode::Cancelled);
    for account in [&success, &tight, &cancelled] {
        let state = account.snapshot();
        assert_eq!((state.state, state.used, state.pending), (LedgerState::Sealed, fixed, 0));
        assert_eq!(state.borrowed, borrowed);
    }
}
