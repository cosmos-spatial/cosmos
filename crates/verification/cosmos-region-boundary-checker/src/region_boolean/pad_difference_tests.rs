use super::{
    Difference, Intersection, PublishedRegion, TOKEN, WORKING_SET_LIMIT, window::assert_same,
    super::{Execution, LineArc, pair_ledger, path, run, run_selected},
};
use crate::{Disk, PublishedRegionGeometry, boolean_published_regions, publish_disk_union};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::ArcDirection::{Clockwise, Counterclockwise};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_region_boundary::RegionComponentKind::{Exterior, Hole, Interior};
use cosmos_runtime::{LedgerState, ResourceLedger};

fn disk([x, y]: [i32; 2], diameter_nm: u32) -> Disk {
    Disk { center: Point::try_from_i32(RawPoint32::new(x, y)).unwrap(), diameter_nm }
}

fn region(disks: &[Disk]) -> PublishedRegion {
    publish_disk_union(disks, TOKEN, 0).unwrap()
}

fn checked_difference(a: &PublishedRegion, b: &PublishedRegion, uses_specialized: bool) -> PublishedRegion {
    let inputs = [a, b];
    let request = path::Request { inputs, operation: Difference };
    let fixed = request.fixed_control(LineArc).unwrap();
    let ledger = pair_ledger(a, b, fixed).unwrap();
    let execute = Execution { ledger: &ledger, cancel: TOKEN, domain: LineArc };
    let mut hit = false;
    let result = request.prepare_with(&execute, true, |strategy, _| {
        assert!(matches!(strategy, path::Strategy::PadDifference));
        hit = true;
    }).unwrap().finish(TOKEN).unwrap();
    assert_eq!(hit, uses_specialized, "专用路径命中状态");
    let fallback = run(inputs, Difference, LineArc, &pair_ledger(a, b, fixed).unwrap(), TOKEN, || {}).unwrap();
    assert_same(&result, &fallback);
    result
}

fn kinds(region: &PublishedRegion) -> [usize; 3] {
    let mut kinds = [0; 3];
    for i in 0..region.component_count() {
        let kind = region.component(i).unwrap().kind;
        kinds[match kind { Exterior => 0, Interior => 1, Hole => 2 }] += 1;
    }
    kinds
}

#[test]
fn pad_difference_strict_drill_uses_direct_publication() {
    let pad = region(&[disk([0, 0], 20)]);
    let drill = region(&[disk([-3, 0], 2)]);
    let output = checked_difference(&pad, &drill, true);
    assert_eq!((output.point_count(), output.edge_count(), output.walk_count(), output.component_count()), (4, 4, 2, 3));
    // 先编号的边界来自孔。左内部分量仍同时持有两条游走。
    assert!(matches!(output.edge(0).unwrap().geometry, PublishedRegionGeometry::Arc { direction: Clockwise, .. }));
    assert!(output.component(1).unwrap().members().eq([0, 1]));
    let empty = checked_difference(&drill, &pad, true);
    assert_eq!(kinds(&empty), [1, 0, 0]);
}

#[test]
fn pad_difference_preserves_exact_multi_holes_and_removes_covered_shell() {
    let left = region(&[disk([0, 0], 20), disk([25, 0], 12), disk([60, 0], 6)]);
    let right = region(&[disk([-4, 0], 2), disk([4, 0], 2), disk([60, 0], 10), disk([80, 0], 2)]);
    let output = checked_difference(&left, &right, true);
    assert_eq!(kinds(&output), [1, 2, 2]);
    assert_eq!(kinds(&checked_difference(&right, &left, true)), [1, 2, 1]);
    let empty = region(&[]);
    assert_same(&checked_difference(&left, &empty, false), &left);
    assert_eq!(kinds(&checked_difference(&empty, &left, false)), [1, 0, 0]);
    assert_eq!(kinds(&checked_difference(&left, &left, false)), [1, 0, 0]);
    drop((left, right));
    // 两份原发布对象释放后，仍可由新结果精确求交。
    let near = region(&[disk([25, 0], 2)]);
    let hit = boolean_published_regions(&output, &near, Intersection, TOKEN).unwrap();
    assert_same(&hit, &near);
}

#[test]
fn pad_difference_distinguishes_union_lens_and_crescent() {
    // 水平中心连线及两种 dy 符号分别改变法向两支的点号比较。
    for y in [0, -3, 3] {
        let disks = [disk([0, 0], 10), disk([4, y], 10)];
        let a = region(&disks[..1]);
        let b = region(&disks[1..]);
        let united = region(&disks);
        let lens = boolean_published_regions(&a, &b, Intersection, TOKEN).unwrap();
        let drills = region(&[disk([-3, 0], 1), disk([2, y / 2], 1)]);
        assert_eq!(kinds(&checked_difference(&united, &drills, true)), [1, 1, 2]);
        assert_eq!(kinds(&checked_difference(&lens, &drills, true)), [1, 1, 1]);
    }
    let left = region(&[disk([0, 0], 10)]);
    let right = region(&[disk([4, 0], 10)]);
    let crescent = checked_difference(&left, &right, false);
    let disjoint = region(&[disk([1, 0], 1)]);
    let nested = region(&[disk([-3, 0], 1)]);
    assert_same(&checked_difference(&crescent, &disjoint, false), &crescent);
    assert_eq!(kinds(&checked_difference(&crescent, &nested, false)), [1, 1, 1]);
}

#[test]
fn pad_difference_falls_back_on_contacts_and_crossing() {
    let a = region(&[disk([0, 0], 10)]);
    for b in [disk([7, 0], 4), disk([3, 0], 4)] {
        checked_difference(&a, &region(&[b]), false);
    }
    let joined_at_point = region(&[disk([0, 0], 10), disk([10, 0], 10)]);
    let far = region(&[disk([40, 0], 4)]);
    assert_same(&checked_difference(&joined_at_point, &far, false), &joined_at_point);

    let pad = region(&[disk([0, 0], 14)]);
    let drill = region(&[disk([5, -3], 10)]);
    let output = checked_difference(&pad, &drill, false);
    assert_eq!(output.edge_count(), 2);
    assert_eq!(kinds(&output), [1, 1, 0]);
    assert!(matches!(output.edge(0).unwrap().geometry, PublishedRegionGeometry::Arc { direction: Counterclockwise, .. }));
    assert!(matches!(output.edge(1).unwrap().geometry, PublishedRegionGeometry::Arc { direction: Clockwise, .. }));
    assert!((0..2).all(|i| output.point(i).unwrap().0.iter().any(|p| p.radical().is_some())));
}

#[test]
fn pad_difference_freeze_rejects_wrong_direction_and_swapped_hole_owners() {
    let pads = region(&[disk([0, 0], 16), disk([20, 0], 16)]);
    let drills = region(&[disk([3, 0], 2), disk([23, 0], 2)]);
    let inputs = [&pads, &drills];
    let request = path::Request { inputs, operation: Difference };
    let fixed = request.fixed_control(LineArc).unwrap();
    for swap_owners in [false, true] {
        let ledger = pair_ledger(&pads, &drills, fixed).unwrap();
        let execute = Execution { ledger: &ledger, cancel: TOKEN, domain: LineArc };
        let failure = request.prepare_with(&execute, true, |strategy, words| {
            assert!(matches!(strategy, path::Strategy::PadDifference));
            let holes = [words[10] as usize, words[11] as usize, words[14] as usize, words[15] as usize];
            assert!(holes.iter().all(|&row| words[row + 6] == 1));
            if !swap_owners {
                words[holes[0] + 6] = 2;
                return;
            }
            // 连同边、游走和成员表交换两孔所属，保持几何和拓扑结构自洽。
            for row in holes { words[row + 4] = 3 - words[row + 4]; }
            for walk in [17, 19] {
                let row = words[walk] as usize;
                words[row] = 3 - words[row];
            }
            let [a, b] = [words[21] as usize, words[22] as usize];
            assert_eq!([words[a + 1], words[b + 1]], [2, 2]);
            words[a + 3] = 3;
            words[b + 2] = 1;
            words[b + 3] = 2;
        }).err().unwrap();
        assert_eq!(failure.code, ErrorCode::CandidateRejected);
        let snapshot = ledger.snapshot();
        assert_eq!((snapshot.used, snapshot.pending), (snapshot.exit, 0));
        ledger.seal().unwrap();
    }
}

#[test]
fn pad_difference_budget_and_commit_cancellation_release_candidate() {
    let a = region(&[disk([0, 0], 20)]);
    let b = region(&[disk([2, 0], 2)]);
    let pair = [&a, &b];
    let fixed = path::Request { inputs: pair, operation: Difference }.fixed_control(LineArc).unwrap();
    let probe = pair_ledger(&a, &b, fixed).unwrap();
    let ok = run_selected(pair, Difference, LineArc, &probe, TOKEN, true, || {}).unwrap();
    let peak = probe.snapshot().high_water;
    assert_eq!(probe.snapshot().state, LedgerState::ClosedWithResult);
    assert_eq!(kinds(&ok), [1, 1, 1]);
    let borrowed = probe.snapshot().borrowed;
    let tight = ResourceLedger::new(borrowed, fixed, peak - 1, WORKING_SET_LIMIT).unwrap();
    let error = run_selected(pair, Difference, LineArc, &tight, TOKEN, true, || {}).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    let snapshot = tight.snapshot();
    assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, fixed, 0));

    let ledger = pair_ledger(&a, &b, fixed).unwrap();
    let state = CancellationState::new();
    let error = run_selected(pair, Difference, LineArc, &ledger, state.token(), true, || {
        state.request_cancel();
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    let snapshot = ledger.snapshot();
    assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, fixed, 0));
}

#[test]
fn pad_difference_dense_index_window_has_a_bounded_fallback() {
    let left = region(&[disk([0, 0], 20)]);
    let drills: Vec<_> = (0..257).map(|k| disk([0, 20 + 4 * k], 2)).collect();
    let right = region(&drills);
    assert_same(&checked_difference(&left, &right, false), &left);
}

#[test]
fn pad_difference_remainder_walk_uses_two_left_support_disks() {
    let left = region(&[disk([0, 0], 16), disk([8, 0], 16)]);
    let right = region(&[disk([1, 0], 8), disk([7, 0], 8)]);
    let output = checked_difference(&left, &right, true);
    assert_eq!(kinds(&output), [1, 1, 1]);
    assert_eq!((output.walk_count(), output.edge_count()), (2, 4));
}

#[test]
fn pad_difference_open_ring_uses_specialized_three_circle_cut() {
    let pad = region(&[disk([0, 0], 12), disk([20, 0], 2)]);
    let drill = region(&[disk([0, 2], 4), disk([4, 0], 6)]);
    let pair = [&pad, &drill];
    let request = path::Request { inputs: pair, operation: Difference };
    let ledger = pair_ledger(&pad, &drill, request.fixed_control(LineArc).unwrap()).unwrap();
    let direct = crate::publication::pad_difference::prepare(pair, &ledger, TOKEN,
        |_| panic!("已证三圆切口应直接构造"), |_| {}).unwrap().unwrap().finish(TOKEN).unwrap();
    assert_same(&direct, &checked_difference(&pad, &drill, true));
    assert_eq!(kinds(&direct), [1, 2, 0]);
    assert_eq!((direct.point_count(), direct.edge_count(), direct.walk_count()), (6, 6, 2));
}

#[test]
fn pad_difference_open_ring_leaves_tangency_and_an_extra_true_hole_to_generic() {
    let pad = region(&[disk([0, 0], 10), disk([20, 0], 2)]);
    let tangent = region(&[disk([0, 0], 6), disk([3, 0], 4)]);
    checked_difference(&pad, &tangent, false);

    let pad = region(&[disk([0, 0], 12), disk([20, 0], 2)]);
    let drill = region(&[disk([0, 2], 4), disk([4, 0], 6), disk([-4, 0], 1)]);
    let pair = [&pad, &drill];
    let request = path::Request { inputs: pair, operation: Difference };
    let ledger = pair_ledger(&pad, &drill, request.fixed_control(LineArc).unwrap()).unwrap();
    let mut visited = false;
    let error = crate::publication::pad_difference::prepare(pair, &ledger, TOKEN, |_| {
        visited = true;
        Err(cosmos_foundation::Error::new(ErrorCode::Cancelled))
    }, |_| panic!("局部通用差失败后不得冻结")).err().unwrap();
    assert!(visited);
    assert_eq!(error.code, ErrorCode::Cancelled);
    assert_eq!((ledger.snapshot().used, ledger.snapshot().pending), (ledger.snapshot().exit, 0));
    ledger.seal().unwrap();
    assert_eq!(kinds(&checked_difference(&pad, &drill, true)), [1, 2, 1]);
}

#[test]
fn pad_difference_remainder_shared_drill_keeps_other_hole_once() {
    // 全部坐标放大四倍，保留半径 1/4 钻的真实关系。
    let left = region(&[disk([-16, 0], 16), disk([16, 0], 16)]);
    let right = region(&[disk([0, 0], 24), disk([-20, 0], 2)]);
    let output = checked_difference(&left, &right, true);
    assert_eq!(kinds(&output), [1, 2, 1]);
    assert_eq!((output.walk_count(), output.edge_count()), (3, 6));
}

#[test]
fn pad_difference_remainder_merge_rejects_forged_side_and_reclaims_temporary_results() {
    let left = region(&[disk([-48, 0], 16), disk([-16, 0], 16), disk([16, 0], 16)]);
    let right = region(&[disk([-48, 0], 4), disk([0, 0], 24), disk([-20, 0], 2)]);
    let output = checked_difference(&left, &right, true);
    assert_eq!(kinds(&output), [1, 3, 2]);
    assert_eq!((output.point_count(), output.walk_count(), output.edge_count()), (10, 5, 10));
    let pair = [&left, &right];
    let request = path::Request { inputs: pair, operation: Difference };
    let fixed = request.fixed_control(LineArc).unwrap();

    let ledger = pair_ledger(&left, &right, fixed).unwrap();
    let execute = Execution { ledger: &ledger, cancel: TOKEN, domain: LineArc };
    let error = request.prepare_with(&execute, true, |strategy, words| {
        assert!(matches!(strategy, path::Strategy::PadDifference));
        // 偏心大钻的反向局部边开向外部。伪造其补侧为一个真实有界孔。
        let edge = (10..20).map(|i| words[i] as usize)
            .find(|&row| words[row + 6] == 1 && words[row + 7] == 0).unwrap();
        assert_eq!(words[edge + 5], 0);
        words[edge + 5] = 4;
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::CandidateRejected);
    let snapshot = ledger.snapshot();
    assert_eq!((snapshot.used, snapshot.pending), (fixed, 0));
    ledger.seal().unwrap();

    let probe = pair_ledger(&left, &right, fixed).unwrap();
    drop(run_selected(pair, Difference, LineArc, &probe, TOKEN, true, || {}).unwrap());
    let observed = probe.snapshot();
    let tight = ResourceLedger::new(observed.borrowed, fixed, observed.high_water - 1, WORKING_SET_LIMIT).unwrap();
    let error = run_selected(pair, Difference, LineArc, &tight, TOKEN, true, || {}).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    let snapshot = tight.snapshot();
    assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, fixed, 0));

    let ledger = pair_ledger(&left, &right, fixed).unwrap();
    let state = CancellationState::new();
    let error = run_selected(pair, Difference, LineArc, &ledger, state.token(), true, || {
        state.request_cancel();
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    let snapshot = ledger.snapshot();
    assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, fixed, 0));
}
