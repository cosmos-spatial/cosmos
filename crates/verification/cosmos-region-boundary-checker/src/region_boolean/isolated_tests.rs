use super::{Difference, Intersection, TOKEN, Union, circle, rect, release};
use super::super::{
    WORKING_SET_LIMIT, borrowed_bytes, isolated::{isolated_control_bytes, run_isolated},
};
use crate::{PublishedIsolatedContacts, RegionRational, boolean_published_regions, isolated_contacts_published_regions};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::ArcDirection::Counterclockwise;
use cosmos_numeric::{IntegerSign, QuadraticBranch};
use cosmos_runtime::{LedgerState, ResourceLedger};

fn integer(value: RegionRational<'_>, expected: i32) {
    match expected.cmp(&0) {
        core::cmp::Ordering::Less => assert!(matches!(value.sign(), IntegerSign::Negative)),
        core::cmp::Ordering::Equal => assert!(matches!(value.sign(), IntegerSign::Zero)),
        core::cmp::Ordering::Greater => assert!(matches!(value.sign(), IntegerSign::Positive)),
    }
    if expected == 0 {
        assert!(value.numerator_limbs().is_empty());
    } else {
        assert_eq!(value.numerator_limbs(), &[expected.unsigned_abs()]);
    }
    assert_eq!(value.denominator_limbs(), &[1]);
}

fn integral_contacts(result: &PublishedIsolatedContacts, expected: &[[i32; 2]]) {
    assert_eq!(result.point_count(), expected.len(), "孤立接触点数量");
    for (index, &expected) in expected.iter().enumerate() {
        let point = result.point(index).unwrap();
        for (coordinate, value) in point.0.into_iter().zip(expected) {
            assert!(coordinate.radical().is_none());
            integer(coordinate.center(), value);
        }
    }
    assert!(result.point(expected.len()).is_none());
}

#[test]
fn contact_survives_area_and_shared_edge_elsewhere() {
    let a_parts = [rect(0, 0, 4, 4), rect(10, 0, 12, 2), rect(20, 0, 22, 2)];
    let b_parts = [rect(2, 2, 6, 6), rect(12, 0, 14, 2), rect(22, 2, 24, 4)];
    let a = release(core::array::from_fn::<_, 12, _>(|i| a_parts[i / 4][i % 4]));
    let b = release(core::array::from_fn::<_, 12, _>(|i| b_parts[i / 4][i % 4]));
    // 正方形交、竖直共边和单一共角位于三个不相交的位置。
    for (left, right) in [(&a, &b), (&b, &a)] {
        integral_contacts(&isolated_contacts_published_regions(left, right, TOKEN).unwrap(), &[[22, 2]]);
    }
}

#[test]
fn lens_contacts_hold_both_quadratic_roots_after_inputs_drop() {
    let contacts = {
        let a = release(circle(0, 2, Counterclockwise));
        let b = release(circle(2, 2, Counterclockwise));
        let bounds = release(rect(-3, -3, 5, 3));
        let lens = boolean_published_regions(&a, &b, Intersection, TOKEN).unwrap();
        let union = boolean_published_regions(&a, &b, Union, TOKEN).unwrap();
        let outside = boolean_published_regions(&bounds, &union, Difference, TOKEN).unwrap();
        isolated_contacts_published_regions(&lens, &outside, TOKEN).unwrap()
    };
    // 两圆方程相减得 x=1；代回得 y²=3。透镜开弧各在另一圆盘内部。
    assert_eq!(contacts.point_count(), 2);
    for (index, expected) in [QuadraticBranch::Negative, QuadraticBranch::Positive].into_iter().enumerate() {
        let [x, y] = contacts.point(index).unwrap().0;
        integer(x.center(), 1);
        assert!(x.radical().is_none());
        integer(y.center(), 0);
        let (branch, radicand) = y.radical().unwrap();
        assert!(matches!((branch, expected),
            (QuadraticBranch::Negative, QuadraticBranch::Negative) |
            (QuadraticBranch::Positive, QuadraticBranch::Positive)));
        integer(radicand, 3);
    }
    assert!(contacts.point(2).is_none());
}

#[test]
fn circle_tangency_counts_but_filled_hole_and_aliases_do_not() {
    let disk = release(circle(0, 2, Counterclockwise));
    let tangent = release(circle(4, 2, Counterclockwise));
    integral_contacts(&isolated_contacts_published_regions(&disk, &tangent, TOKEN).unwrap(), &[[2, 0]]);
    let outer = release(circle(0, 4, Counterclockwise));
    let ring = boolean_published_regions(&outer, &disk, Difference, TOKEN).unwrap();
    let empty = release([]);
    for (left, right) in [(&ring, &disk), (&disk, &ring), (&disk, &disk), (&disk, &empty),
        (&empty, &disk), (&empty, &empty)] {
        integral_contacts(&isolated_contacts_published_regions(left, right, TOKEN).unwrap(), &[]);
    }
}

#[test]
fn rejects_swapped_coordinate_axes_in_the_frozen_record() {
    let a = release(rect(0, 0, 4, 2));
    let b = release(rect(4, 2, 6, 4));
    let exit = isolated_control_bytes().unwrap();
    let ledger = ResourceLedger::new(borrowed_bytes(&a, &b).unwrap(), exit, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let injected = run_isolated([&a, &b], &ledger, TOKEN, |words| {
        // 两个非零整坐标等长，交换完整坐标记录得到仍可解码的 (2,4)。
        assert_eq!(words[0], 1);
        assert_eq!(words.len(), 13);
        words[1..].rotate_left(6);
    }, || panic!("错点通过了冻结核对"));
    assert_eq!(injected.err().unwrap().code, ErrorCode::CandidateRejected);
    let state = ledger.snapshot();
    assert_eq!((state.state, state.used, state.pending), (LedgerState::Sealed, exit, 0));
}

#[test]
fn resource_failure_and_final_cancellation_release_the_result_and_scratch() {
    let a = release(rect(0, 0, 4, 2));
    let b = release(rect(4, 2, 6, 4));
    let inputs = [&a, &b];
    let borrowed = borrowed_bytes(&a, &b).unwrap();
    let exit = isolated_control_bytes().unwrap();
    let fixed = borrowed + exit;
    let abort = || panic!("失败调用到达提交");
    let cancelled_early = CancellationState::new();
    cancelled_early.request_cancel();
    let early = ResourceLedger::new(borrowed, exit, fixed, fixed).unwrap();
    let stopped = run_isolated(inputs, &early, cancelled_early.token(), |_| {}, abort);
    assert_eq!(stopped.err().unwrap().code, ErrorCode::Cancelled);
    let state = early.snapshot();
    assert_eq!((state.state, state.used, state.pending, state.high_water), (LedgerState::Sealed, exit, 0, fixed));

    let success = ResourceLedger::new(borrowed, exit, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let result = run_isolated(inputs, &success, TOKEN, |_| {}, || {}).unwrap();
    integral_contacts(&result, &[[4, 2]]);
    let committed = exit + result.allocation_bytes();
    let state = success.snapshot();
    assert_eq!((state.state, state.used, state.pending), (LedgerState::ClosedWithResult, committed, 0));
    assert!(state.high_water > borrowed + committed);

    let limit = success.snapshot().high_water - 1;
    let tight = ResourceLedger::new(borrowed, exit, limit, limit).unwrap();
    let limited = run_isolated(inputs, &tight, TOKEN, |_| {}, abort);
    assert_eq!(limited.err().unwrap().code, ErrorCode::BudgetExceeded);
    let state = tight.snapshot();
    assert_eq!((state.state, state.used, state.pending), (LedgerState::Sealed, exit, 0));
    assert!(state.high_water > fixed);

    let last = ResourceLedger::new(borrowed, exit, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let cancellation = CancellationState::new();
    let stopped = run_isolated(inputs, &last, cancellation.token(), |_| {}, || {
        let state = last.snapshot();
        assert_eq!((state.state, state.used, state.pending), (LedgerState::Open, committed, 0));
        cancellation.request_cancel();
    });
    assert_eq!(stopped.err().unwrap().code, ErrorCode::Cancelled);
    let state = last.snapshot();
    assert_eq!((state.state, state.used, state.pending), (LedgerState::Sealed, exit, 0));
}
