use super::{Intersection, PublishedRegion, TOKEN, point, rect, release};
use super::super::{WORKING_SET_LIMIT, borrowed_bytes, ordinary::{ordinary_control_bytes, run_ordinary}};
use crate::{
    PublishedOrdinaryIntersection, PublishedRegionGeometry, RegionPoint, boolean_published_regions,
    contact_curves_published_regions, isolated_contacts_published_regions,
    ordinary_intersection_published_regions_with_outer_control,
};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_numeric::IntegerSign;
use cosmos_runtime::{LedgerState, ResourceLedger};

fn mixed_inputs() -> [PublishedRegion; 2] {
    let left = [rect(0, 0, 4, 4), rect(10, 0, 12, 2), rect(20, 0, 22, 2)];
    let right = [rect(2, 2, 6, 6), rect(12, 0, 14, 2), rect(22, 2, 24, 4)];
    [left, right].map(|side| release(core::array::from_fn::<_, 12, _>(|i| side[i / 4][i % 4])))
}

fn assert_mixed((area, curves, points): &PublishedOrdinaryIntersection) {
    let xy = |point: RegionPoint<'_>| point.0.map(|coordinate| {
        assert!(coordinate.radical().is_none());
        let value = coordinate.center();
        assert_eq!(value.denominator_limbs(), [1]);
        match (value.sign(), value.numerator_limbs()) {
            (IntegerSign::Zero, []) => 0,
            (IntegerSign::Positive, &[word]) => word,
            _ => panic!("预期非负整坐标"),
        }
    });
    let expected = [[2, 2], [2, 4], [4, 2], [4, 4]].map(|p| p.map(|x| (x, 1)));
    assert_eq!(area.point_count(), 4);
    assert_eq!(std::array::from_fn::<_, 4, _>(|i| point(area, i)), expected);
    assert_eq!(area.walk_count(), 1);
    assert_eq!(area.edge_count(), 4);

    assert_eq!(curves.curve_count(), 1);
    let curve = curves.curve(0).unwrap();
    assert!(matches!(curve.geometry, PublishedRegionGeometry::Segment { .. }));
    assert_eq!(curve.endpoints.map(xy), [[12, 0], [12, 2]]);
    assert_eq!(points.point_count(), 1);
    assert_eq!(xy(points.point(0).unwrap()), [22, 2]);
}

fn result_bytes((area, curves, points): &PublishedOrdinaryIntersection) -> u64 {
    area.borrowed_bytes().unwrap() - core::mem::size_of::<PublishedRegion>() as u64
        + curves.allocation_bytes() + points.allocation_bytes()
}

#[test]
fn group_publishes_once_and_rolls_back_late_failure() {
    let [a, b] = mixed_inputs();
    let inputs = [&a, &b];
    let borrowed = borrowed_bytes(&a, &b).unwrap();
    let exit = ordinary_control_bytes().unwrap();
    let ledger = |limit| ResourceLedger::new(borrowed, exit, limit, limit).unwrap();
    let assert_sealed = |ledger: &ResourceLedger| {
        let after = ledger.snapshot();
        assert_eq!((after.state, after.used, after.pending), (LedgerState::Sealed, exit, 0));
    };
    let abort = || panic!("失败调用不得到达移交");

    let success = ledger(WORKING_SET_LIMIT);
    let result = run_ordinary(inputs, &success, TOKEN, |_| {}, || {}).unwrap();
    assert_mixed(&result);
    let committed = exit + result_bytes(&result);
    let after = success.snapshot();
    assert_eq!((after.state, after.used, after.pending), (LedgerState::ClosedWithResult, committed, 0));
    assert!(after.high_water > borrowed + committed);

    let budget = ledger(after.high_water - 1);
    let err = run_ordinary(inputs, &budget, TOKEN, |_| {}, abort).err().unwrap();
    assert_eq!(err.code, ErrorCode::BudgetExceeded);
    assert_sealed(&budget);

    let corrupted = ledger(WORKING_SET_LIMIT);
    let err = run_ordinary(inputs, &corrupted, TOKEN, |words| {
        // 第三份已编码为 (22,2)，交换两坐标的记录。这时前两份均已检查和冻结。
        assert_eq!(words.len(), 13);
        assert_eq!(words[0], 1);
        words[1..].rotate_left(6);
    }, abort).err().unwrap();
    assert_eq!(err.code, ErrorCode::CandidateRejected);
    assert_sealed(&corrupted);

    let cancellation = CancellationState::new();
    let cancelled = ledger(WORKING_SET_LIMIT);
    let err = run_ordinary(inputs, &cancelled, cancellation.token(), |_| {}, || {
        let before = cancelled.snapshot();
        assert_eq!((before.state, before.used, before.pending), (LedgerState::Open, committed, 0));
        cancellation.request_cancel();
    }).err().unwrap();
    assert_eq!(err.code, ErrorCode::Cancelled);
    assert_sealed(&cancelled);
    assert_eq!(cancelled.snapshot().high_water, after.high_water);
}

#[test]
#[ignore = "有限配对计时，使用 Release 和单测试线程"]
fn compare_single_overlay_with_three_independent_calls() {
    use std::{hint::black_box, time::Instant};

    let [a, b] = mixed_inputs();
    let combined = || ordinary_intersection_published_regions_with_outer_control(&a, &b, TOKEN, 0).unwrap();
    let separate = || (
        boolean_published_regions(&a, &b, Intersection, TOKEN).unwrap(),
        contact_curves_published_regions(&a, &b, TOKEN).unwrap(),
        isolated_contacts_published_regions(&a, &b, TOKEN).unwrap(),
    );
    assert_mixed(&combined());
    assert_mixed(&separate());

    const N: usize = 15;
    let measure = |op: &dyn Fn() -> PublishedOrdinaryIntersection| {
        let start = Instant::now();
        for _ in 0..3 { drop(black_box(op())); }
        start.elapsed().as_nanos() / 3
    };
    let mut combined_ns = [0; N];
    let mut separate_ns = [0; N];
    for i in 0..N {
        (combined_ns[i], separate_ns[i]) = if i % 2 == 0 {
            (measure(&combined), measure(&separate))
        } else {
            let separate = measure(&separate);
            (measure(&combined), separate)
        };
    }
    println!("三层混合输入每块平均计时样本（ns/次）");
    println!("单排列 {combined_ns:?}");
    println!("逐项 {separate_ns:?}");
    combined_ns.sort_unstable();
    separate_ns.sort_unstable();
    println!("样本中位数（ns/次） 单排列={} 逐项={}", combined_ns[N / 2], separate_ns[N / 2]);
}
