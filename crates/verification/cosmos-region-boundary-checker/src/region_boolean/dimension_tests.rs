use super::{Difference, Intersection, TOKEN, Union, circle, rect, release};
use super::super::{
    PublishedRegion, WORKING_SET_LIMIT, borrowed_bytes, control::dimension_control_bytes,
    dimension::run_dimension,
};
use crate::{boolean_published_regions, intersection_dimension_published_regions};
use cosmos_foundation::{CancellationState, ErrorCode, ErrorStage};
use cosmos_intersection::ArcDirection::Counterclockwise;
use cosmos_region_boundary::RegionIntersectionDimension::{self, Area, Curve, Empty, Point};
use cosmos_runtime::{LedgerState, ResourceLedger};

fn expect_symmetric(a: &PublishedRegion, b: &PublishedRegion, expected: RegionIntersectionDimension) {
    for (left, right) in [(a, b), (b, a)] {
        assert_eq!(intersection_dimension_published_regions(left, right, TOKEN).unwrap(), expected);
    }
}

#[test]
fn externally_tangent_disks_share_only_a_point() {
    let a = release(circle(0, 2, Counterclockwise));
    let b = release(circle(4, 2, Counterclockwise));
    expect_symmetric(&a, &b, Point);
}

#[test]
fn rectangle_interval_oracle_and_self_queries() {
    let square = release(rect(0, 0, 4, 4));
    // 各轴闭区间交分别提供空集、单坐标或非零区间。
    for (bounds, expected) in [
        ([4, 4, 6, 6], Point),
        ([4, 1, 6, 3], Curve),
        ([2, 2, 6, 6], Area),
        ([1, 1, 3, 3], Area),
        ([5, 4, 6, 6], Empty),
    ] {
        let [x, y, u, v] = bounds;
        expect_symmetric(&square, &release(rect(x, y, u, v)), expected);
    }
    let empty = release([]);
    expect_symmetric(&square, &empty, Empty);
    assert_eq!(intersection_dimension_published_regions(&square, &square, TOKEN).unwrap(), Area);
    assert_eq!(intersection_dimension_published_regions(&empty, &empty, TOKEN).unwrap(), Empty);
}

#[test]
fn separate_components_can_contribute_different_dimensions() {
    let parts = [rect(0, 0, 2, 2), rect(10, 3, 12, 5)];
    let a = release(core::array::from_fn::<_, 8, _>(|i| parts[i / 4][i % 4]));
    let b = release(rect(2, 2, 10, 3));
    expect_symmetric(&a, &b, Point);
    // B 的左边界成为一条共边，另一处分量仍只与其共角。
    let b = release(rect(2, 1, 10, 3));
    expect_symmetric(&a, &b, Curve);
}

#[test]
fn disk_that_fills_a_hole_shares_only_the_inner_circle() {
    let disk = release(circle(0, 2, Counterclockwise));
    let ring = {
        let outer = release(circle(0, 4, Counterclockwise));
        boolean_published_regions(&outer, &disk, Difference, TOKEN).unwrap()
    };
    expect_symmetric(&ring, &disk, Curve);
    let inside_hole = release(circle(0, 1, Counterclockwise));
    expect_symmetric(&ring, &inside_hole, Empty);
}

#[test]
fn chained_lens_and_punctured_rectangle_share_two_quadratic_vertices() {
    let (lens, outside) = {
        let a = release(circle(0, 2, Counterclockwise));
        let b = release(circle(2, 2, Counterclockwise));
        let bounds = release(rect(-3, -3, 5, 3));
        let lens = boolean_published_regions(&a, &b, Intersection, TOKEN).unwrap();
        let union = boolean_published_regions(&a, &b, Union, TOKEN).unwrap();
        let outside = boolean_published_regions(&bounds, &union, Difference, TOKEN).unwrap();
        (lens, outside)
    };
    for region in [&lens, &outside] {
        let count = (0..region.point_count()).filter(|&i| {
            region.point(i).unwrap().0[1].radical().is_some()
        }).count();
        assert_eq!(count, 2);
    }
    // 透镜内部不在外壳中，透镜的开弧各在另一圆盘内部。两区只共 (1, ±√3)。
    expect_symmetric(&lens, &outside, Point);
}

#[test]
fn budget_and_cancellation_seal_without_retaining_temporary_storage() {
    let a = release(rect(0, 0, 4, 4));
    let b = release(rect(4, 0, 6, 4));
    let inputs = [&a, &b];
    let borrowed = borrowed_bytes(&a, &b).unwrap();
    let exit = dimension_control_bytes().unwrap();
    let fixed = borrowed + exit;

    let cancelled = CancellationState::new();
    cancelled.request_cancel();
    let err = intersection_dimension_published_regions(&a, &b, cancelled.token()).unwrap_err();
    assert_eq!((err.code, err.stage, err.input_index), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation), None));
    let early = ResourceLedger::new(borrowed, exit, fixed, fixed).unwrap();
    let err = run_dimension(inputs, &early, cancelled.token(), || panic!("已取消调用进入终裁")).unwrap_err();
    assert_eq!((err.code, err.stage, err.input_index), (ErrorCode::Cancelled, Some(ErrorStage::ResourceAdmission), None));
    let snapshot = early.snapshot();
    assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, exit, 0));
    assert_eq!(snapshot.high_water, fixed);

    let success = ResourceLedger::new(borrowed, exit, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    assert_eq!(run_dimension(inputs, &success, TOKEN, || {}).unwrap(), Curve);
    let snapshot = success.snapshot();
    assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, exit, 0));
    assert!(snapshot.high_water > fixed);

    let limit = success.snapshot().high_water - 1;
    let tight = ResourceLedger::new(borrowed, exit, limit, limit).unwrap();
    let err = run_dimension(inputs, &tight, TOKEN, || panic!("预算不足已到达终裁")).unwrap_err();
    assert_eq!(err.code, ErrorCode::BudgetExceeded);
    let snapshot = tight.snapshot();
    assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, exit, 0));
    assert!(snapshot.high_water > fixed);

    let last = ResourceLedger::new(borrowed, exit, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let cancellation = CancellationState::new();
    let err = run_dimension(inputs, &last, cancellation.token(), || {
        let snapshot = last.snapshot();
        assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, exit, 0));
        assert_eq!(snapshot.high_water, success.snapshot().high_water);
        cancellation.request_cancel();
    }).unwrap_err();
    assert_eq!((err.code, err.stage, err.input_index), (ErrorCode::Cancelled, Some(ErrorStage::Commit), None));
}
