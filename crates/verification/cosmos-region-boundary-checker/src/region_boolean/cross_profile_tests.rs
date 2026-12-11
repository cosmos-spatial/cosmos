use super::{Intersection, InputDomain::LineArc, TOKEN, WORKING_SET_LIMIT, borrowed_bytes, control_bytes, rect, release, run};
use crate::{PublishedRegion, boolean_published_regions, event_merge_support::{Spec, arc, fragments, line},
    publication::cross_profile, publish_raw_directed_region};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::{ArcDirection::{Clockwise, Counterclockwise}, ContourClosure::Closed, ContourInput};
use cosmos_region_boundary::RegionComponentKind::Hole;
use cosmos_runtime::{LedgerState, ResourceLedger};

fn publish<const N: usize>(edges: [Spec; N], ends: &[usize]) -> PublishedRegion {
    fragments(edges, |edges| {
        let mut start = 0;
        let contours = ends.iter().map(|&end| {
            let fragments = &edges[start..end];
            start = end;
            ContourInput { fragments, closure: Closed }
        }).collect::<Vec<_>>();
        assert_eq!(start, N);
        publish_raw_directed_region(&contours, TOKEN).unwrap()
    })
}

fn disk(x: i32, y: i32, radius: i32, hole: bool) -> [Spec; 2] {
    let carrier = [x, y, radius * radius];
    let a = [x + radius, y];
    let b = [x - radius, y];
    let view = if hole { Clockwise } else { Counterclockwise };
    [arc(carrier, a, b, view), arc(carrier, b, a, view)]
}

fn capsule(x: i32, y: i32, r: i32, length: i32) -> [Spec; 4] {
    let z = x + length;
    let [t, b] = [y + r, y - r];
    [
        line([0, 1, -b], [x, b], [z, b]),
        arc([z, y, r*r], [z, b], [z, t], Counterclockwise),
        line([0, 1, -t], [z, t], [x, t]),
        arc([x, y, r*r], [x, t], [x, b], Counterclockwise),
    ]
}

fn ledger([a, b]: [&PublishedRegion; 2], capacity: u64) -> ResourceLedger {
    let control = control_bytes(LineArc).unwrap().max(cross_profile::control_bytes().unwrap());
    ResourceLedger::new(borrowed_bytes(a,b).unwrap(), control, capacity, capacity).unwrap()
}

fn verify_profile(a: &PublishedRegion, b: &PublishedRegion) -> PublishedRegion {
    let inputs = [a, b];
    let fast = cross_profile::prepare(inputs, &ledger(inputs, WORKING_SET_LIMIT), TOKEN, |_| {})
        .unwrap().expect("必须命中跨输入策略").finish(TOKEN).unwrap();
    let expected = run(inputs, Intersection, LineArc, &ledger(inputs, WORKING_SET_LIMIT), TOKEN, || {}).unwrap();
    super::window::assert_same(&fast, &expected);
    let public = boolean_published_regions(b, a, Intersection, TOKEN).unwrap();
    super::window::assert_same(&fast, &public);
    fast
}

#[test]
fn cross_profile_cuts_outside_and_hole_with_exact_numbering() {
    for (x, y, s) in [(0, 0, 1), (100_000_000, 50_000_000, 4001)] {
        let [l, a, u, b] = capsule(x, y, 8 * s, 8 * s);
        let [h0, h1] = disk(x + 8 * s, y, 3 * s, true);
        let a = publish([l, a, u, b, h0, h1], &[4, 6]);
        let b = publish(disk(x + 14 * s, y, 5 * s, false), &[2]);
        let result = verify_profile(&a, &b);
        assert_eq!((result.point_count(), result.edge_count(), result.walk_count()), (4, 4, 1));
        drop(a);
        drop(b);
        let copy = boolean_published_regions(&result, &result, Intersection, TOKEN).unwrap();
        super::window::assert_same(&result, &copy);
    }
}

#[test]
fn cross_profile_classifies_containment_complete_holes_and_empty() {
    let [left, right] = disk(0, 0, 18, false);
    let [h0, h1] = disk(-6, 0, 2, true);
    let [h2, h3] = disk(7, 0, 2, true);
    let a = publish([left, right, h0, h1, h2, h3], &[2, 4, 6]);
    let container = publish(disk(0, 0, 22, false), &[2]);
    let complete = verify_profile(&a, &container);
    assert_eq!(complete.walk_count(), 3);
    assert_eq!((0..complete.component_count()).filter(|&id| complete.component(id).unwrap().kind == Hole).count(), 2);
    let in_hole = publish(disk(-6, 0, 1, false), &[2]);
    assert_eq!(verify_profile(&a, &in_hole).edge_count(), 0);
    let in_copper = publish(disk(0, 0, 2, false), &[2]);
    super::window::assert_same(&in_copper, &verify_profile(&a, &in_copper));
    let disjoint = publish(disk(30, 0, 1, false), &[2]);
    assert_eq!(verify_profile(&a, &disjoint).edge_count(), 0);
}

#[test]
fn cross_profile_checks_every_shell_in_a_one_to_many_projection() {
    let a = publish(disk(0, 0, 20, false), &[2]);
    let [b0, b1] = disk(-7, 0, 3, false);
    let [b2, b3] = disk(9, 0, 4, false);
    let b = publish([b0, b1, b2, b3], &[2, 4]);
    let result = verify_profile(&a, &b);
    assert_eq!((result.point_count(), result.walk_count()), (4, 2));
    super::window::assert_same(&b, &result);
}

#[test]
fn cross_profile_certifies_the_full_right_cap_projection() {
    let a = publish(capsule(0, 0, 5, 8), &[4]);
    let b = publish(disk(11, 0, 1, false), &[2]);
    let result = verify_profile(&a, &b);
    super::window::assert_same(&b, &result);
}

#[test]
fn cross_profile_connects_holes_to_exterior_and_separates_material_lobes() {
    let [a0, a1] = disk(0, 0, 10, false);
    let [a2, a3] = disk(3, 0, 4, true);
    let [b0, b1] = disk(10, 0, 9, false);
    let [b2, b3] = disk(7, 0, 4, true);
    let a = publish([a0, a1, a2, a3], &[2, 4]);
    let b = publish([b0, b1, b2, b3], &[2, 4]);
    let result = verify_profile(&a, &b);
    assert_eq!((result.walk_count(), result.component_count()), (2, 3));
    assert_eq!(result.component(0).unwrap().member_count(), result.edge_count());
}

#[test]
fn cross_profile_handles_shell_join_and_reverts_to_exact_general_path() {
    let a = publish(capsule(0, 0, 5, 8), &[4]);
    let clip = publish(disk(0, 0, 7, false), &[2]);
    // 半径 7 与水平线高度 5 在 sqrt(24) 处相交，本策略仅收有理横根。
    let states = [clip, publish(disk(4, 1, 5, false), &[2]), release(rect(-6, -6, 15, 6))];
    for b in &states {
        let inputs = [&a, b];
        let state = ledger(inputs, WORKING_SET_LIMIT);
        assert!(cross_profile::prepare(inputs, &state, TOKEN, |_| {}).unwrap().is_none());
        assert_eq!(state.snapshot().used, state.snapshot().exit);
        let result = boolean_published_regions(&a, b, Intersection, TOKEN).unwrap();
        let generic = run(inputs, Intersection, LineArc, &ledger(inputs, WORKING_SET_LIMIT), TOKEN, || {}).unwrap();
        super::window::assert_same(&result, &generic);
    }
    let r = publish(disk(4, 0, 5, false), &[2]);
    // 水平线在圆顶与同高轮廓接触时交回通用路径。
    assert!(cross_profile::prepare([&a, &r], &ledger([&a,&r], WORKING_SET_LIMIT), TOKEN, |_| {}).unwrap().is_none());
    let a = publish(capsule(0, 0, 3, 8), &[4]);
    let b = publish(disk(4, 0, 5, false), &[2]);
    assert!(verify_profile(&a, &b).edge_count() >= 4);
}

#[test]
fn cross_profile_rejects_frozen_mutation_and_releases_resources() {
    let a = publish(disk(0, 0, 7, false), &[2]);
    let b = publish(disk(5, 0, 6, false), &[2]);
    let inputs = [&a, &b];
    let control = ledger(inputs, WORKING_SET_LIMIT);
    let prepared = cross_profile::prepare(inputs, &control, TOKEN, |_| {}).unwrap().unwrap();
    let peak = control.snapshot().high_water;
    drop(prepared.finish(TOKEN).unwrap());
    assert_eq!(control.snapshot().state, LedgerState::ClosedWithResult);

    let tight = ledger(inputs, peak - 1);
    let exhausted = super::super::run_selected(inputs, Intersection, LineArc, &tight, TOKEN, true, || panic!("预算不足时到达提交"));
    assert_eq!(exhausted.err().unwrap().code, ErrorCode::BudgetExceeded);
    assert_eq!((tight.snapshot().state, tight.snapshot().used, tight.snapshot().pending), (LedgerState::Sealed, tight.snapshot().exit, 0));

    let ledger = ledger(inputs, WORKING_SET_LIMIT);
    let error = cross_profile::prepare(inputs, &ledger, TOKEN, |words| {
        let first = words[0] as usize;
        words[first + 1] ^= 1;
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::CandidateRejected);
    assert_eq!(ledger.snapshot().used, ledger.snapshot().exit);
    assert!(peak > ledger.snapshot().exit);

    let state = CancellationState::new();
    let prepared = cross_profile::prepare(inputs, &ledger, state.token(), |_| {}).unwrap().unwrap();
    state.request_cancel();
    assert_eq!(prepared.finish(state.token()).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(ledger.snapshot().used, ledger.snapshot().exit);
}
