use super::{rect, release, window::assert_same};
use crate::{
    DirectedFragment, Disk, PublishedRegion, boolean_published_regions, publish_disk_union,
    region_boolean::{Execution, LineArc, WORKING_SET_LIMIT, borrowed_bytes, local_intersection, pair_ledger,
        path::{Request, Strategy}, publish_integer_contours, run_selected},
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::MaterialBooleanOperation::{Difference, Intersection, Union};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_runtime::{LedgerState, ResourceLedger};

pub(super) const TOKEN: CancellationToken<'static> = CancellationToken::empty();

#[path = "local_intersection/perforated_tests.rs"]
mod perforated;

pub(in crate::region_boolean) fn disk([x, y]: [i32; 2], diameter_nm: u32) -> Disk {
    Disk { center: Point::try_from_i32(RawPoint32::new(x, y)).unwrap(), diameter_nm }
}

fn disks(input: &[Disk]) -> PublishedRegion {
    publish_disk_union(input, TOKEN, 0).unwrap()
}

pub(in crate::region_boolean) fn padded(input: &[Disk]) -> PublishedRegion {
    let raw: Vec<_> = input.iter().copied().chain((0..64).map(|i| disk([100 + 6*i, 15], 4))).collect();
    disks(&raw)
}

pub(in crate::region_boolean) fn rectangular_window([xmin, ymin, xmax, ymax]: [i32; 4]) -> PublishedRegion {
    release(rect(xmin, ymin, xmax, ymax))
}

fn request(inputs: [&PublishedRegion; 2]) -> Request<'_> {
    Request { inputs, operation: Intersection }
}

pub(in crate::region_boolean) fn ledger(inputs: [&PublishedRegion; 2]) -> ResourceLedger {
    pair_ledger(inputs[0], inputs[1], request(inputs).fixed_control(LineArc).unwrap()).unwrap()
}

fn general(inputs: [&PublishedRegion; 2]) -> PublishedRegion {
    run_selected(inputs, Intersection, LineArc, &ledger(inputs), TOKEN, false, || {}).unwrap()
}

fn specialized(inputs: [&PublishedRegion; 2], local: bool) -> PublishedRegion {
    let budget = ledger(inputs);
    let execute = Execution { ledger: &budget, cancel: TOKEN, domain: LineArc };
    let mut hit = false;
    let result = request(inputs).prepare_with(&execute, true, |strategy, _| {
        hit |= matches!(strategy, Strategy::LocalIntersection);
    }).unwrap().finish(TOKEN).unwrap();
    assert_eq!(hit, local, "局部路径命中和预期不同");
    result
}

#[test]
fn local_intersection_preserves_shared_point() {
    let input = [disk([0, 0], 4), disk([4, 0], 4)];
    let board = padded(&input);
    let window = release(rect(-3, -3, 7, 3));
    let result = specialized([&board, &window], true);
    assert_same(&result, &disks(&input));
    assert_eq!((result.point_count(), result.edge_count(), result.walk_count()), (3, 4, 2));
}

#[test]
fn local_intersection_preserves_small_window_hole_and_disjoint_result() {
    // 小侧的孔原样进入局部排列。
    let main = padded(&[disk([0, 0], 24)]);
    let a = release(rect(-6, -6, 6, 6));
    let b = release(rect(-2, -2, 2, 2));
    let ring = boolean_published_regions(&a, &b, Difference, TOKEN).unwrap();
    assert_same(&specialized([&main, &ring], true), &ring);

    let far = release(rect(-30, -30, -20, -20));
    assert_eq!(specialized([&main, &far], true).edge_count(), 0);
}

#[test]
fn local_intersection_falls_back_for_board_hole_retention_limit_and_small_inputs() {
    let a = release(rect(-6, -6, 6, 6));
    let b = release(rect(-2, -2, 2, 2));
    let ring = boolean_published_regions(&a, &b, Difference, TOKEN).unwrap();
    let board = padded(&[]);
    let board_with_hole = boolean_published_regions(&board, &ring, Union, TOKEN).unwrap();
    let too_broad = release(rect(50, -1, 510, 30));
    for inputs in [[&board_with_hole, &b], [&too_broad, &board], [&a, &b]] {
        let probe = ledger(inputs);
        let execute = Execution { ledger: &probe, cancel: TOKEN, domain: LineArc };
        assert!(local_intersection::prepare(inputs, &execute, |_| panic!("资格不足却开始写成品")).unwrap().is_none());
        assert_eq!((probe.snapshot().used, probe.snapshot().pending), (probe.snapshot().exit, 0));
        assert_same(&specialized(inputs, false), &general(inputs));
    }
}

#[test]
fn local_intersection_checks_frozen_output_budget_and_final_cancellation() {
    let board = padded(&[disk([0, 0], 8)]);
    let window = release(rect(-7, -7, 7, 7));
    let inputs = [&board, &window];

    let account = ledger(inputs);
    let execute = Execution { ledger: &account, cancel: TOKEN, domain: LineArc };
    let result = request(inputs).prepare_with(&execute, true, |strategy, words| {
        assert!(matches!(strategy, Strategy::LocalIntersection));
        words[0] += 1;
    });
    assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
    assert_eq!((account.snapshot().used, account.snapshot().pending), (account.snapshot().exit, 0));
    account.seal().unwrap();

    let full = ledger(inputs);
    let result = run_selected(inputs, Intersection, LineArc, &full, TOKEN, true, || {}).unwrap();
    assert_eq!(result.edge_count(), 2);
    let peak = full.snapshot().high_water;
    let exit = full.snapshot().exit;
    let borrowed = borrowed_bytes(&board, &window).unwrap();
    assert!(peak < WORKING_SET_LIMIT && peak > exit + borrowed);
    let tight = ResourceLedger::new(borrowed, exit, peak - 1, peak - 1).unwrap();
    let error = run_selected(inputs, Intersection, LineArc, &tight, TOKEN, true, || panic!("预算不足却达到提交"));
    assert_eq!(error.err().unwrap().code, ErrorCode::BudgetExceeded);
    assert_eq!((tight.snapshot().state, tight.snapshot().used, tight.snapshot().pending), (LedgerState::Sealed, exit, 0));

    let stopped = ledger(inputs);
    let state = CancellationState::new();
    let error = run_selected(inputs, Intersection, LineArc, &stopped, state.token(), true, || state.request_cancel());
    assert_eq!(error.err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!((stopped.snapshot().state, stopped.snapshot().used, stopped.snapshot().pending), (LedgerState::Sealed, exit, 0));
}
