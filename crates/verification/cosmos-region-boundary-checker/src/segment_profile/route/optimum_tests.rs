use super::{RouteDomain, RoutePiece, entry, margin, optimum, optimum_check, optimum_view::View};
use crate::segment_profile::{ClearanceCondition, ClearanceObstacle, map::point_order};
use core::mem::size_of_val;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_region_boundary::{ClearanceSupport, segment_profile::Exact};
use cosmos_runtime::{BudgetedScratch, LedgerState, ResourceLedger};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn target(q: Point, threshold_nm: u32) -> ClearanceObstacle {
    ClearanceObstacle { support: ClearanceSupport::Point(q), threshold_nm }
}

fn with_check(
    set: &super::RouteFeasible<'_>, q: Point,
    test: impl FnOnce(&mut dyn FnMut(usize, &[u64]) -> cosmos_foundation::Result<(super::RouteVisit, bool)>),
) {
    let cancel = CancellationToken::empty();
    let ledger = optimum::account(set, None, cancel).unwrap();
    let mut space = BudgetedScratch::try_allocate_filled(&ledger, Exact::words().unwrap(), 0u32, cancel).unwrap();
    let mut verify = |witness, words: &[u64]| {
        let view = View { profile: set.profile, reference: q, words };
        optimum_check::verify(&view, set.runs.as_slice(), witness, space.as_mut_slice(),
            |a, b| point_order::compare([a, b], q, &mut None, &ledger, cancel), cancel)
    };
    test(&mut verify);
    drop(space);
    ledger.seal().unwrap();
}

#[test]
fn reject_a_false_witness_a_missing_visit_or_extra_open_cell() {
    let q = p(0, 0);
    let [a, b] = [p(-3, 1), p(3, 1)];
    let pieces = [RoutePiece::Line([a, b]), RoutePiece::Line([b, a])];
    let cancel = CancellationToken::empty();
    let map = entry::publish_route_clearance_profile(
        &pieces, RouteDomain::Loop, target(q, 0), cancel, 0,
    ).unwrap();
    let set = map.feasible(ClearanceCondition::AtLeast).unwrap();
    with_check(&set, q, |verify| {
        let both = [1, 1, 3, 3];
        assert!(verify(1, &both).unwrap().1);
        for (key, runs) in [(0, &both[..]), (3, &both), (1, &[1, 1]), (1, &[1, 3]), (1, &[3, 3, 1, 1])] {
            assert_eq!(verify(key, runs).err().unwrap().code, ErrorCode::CandidateRejected);
        }
    });
}

#[test]
fn reject_an_infeasible_closer_cut_and_a_false_attainment() {
    let q = p(0, 0);
    let pieces = [RoutePiece::Line([q, p(6, 0)])];
    let cancel = CancellationToken::empty();
    let map = entry::publish_route_clearance_profile(
        &pieces, RouteDomain::Travel, target(q, 2), cancel, 0,
    ).unwrap();
    let set = map.feasible(ClearanceCondition::StrictlyGreater).unwrap();
    with_check(&set, q, |verify| {
        assert!(!verify(2, &[]).unwrap().1);
        for (key, runs) in [(0, &[][..]), (2, &[2, 2]), (3, &[]), (4, &[4, 4])] {
            assert_eq!(verify(key, runs).err().unwrap().code, ErrorCode::CandidateRejected);
        }
    });
}

#[test]
fn cost_includes_both_results_and_the_borrowed_group_on_failure_and_lookup() {
    let q = p(0, 0);
    let pieces = [RoutePiece::Line([p(-5, 1), p(5, 1)])];
    let targets = [target(q, 2), target(q, 3)];
    let map = margin::publish_route_margin_profile(
        &pieces, RouteDomain::Travel, &targets, CancellationToken::empty(), 0,
    ).unwrap();
    let set = map.feasible(ClearanceCondition::AtLeast).unwrap();
    let state = CancellationState::new();
    let ledger = optimum::account(&set, None, state.token()).unwrap();
    let initial = ledger.snapshot();
    assert_eq!(initial.borrowed, (size_of_val(&pieces) + size_of_val(&targets)
        + size_of_val(&map) + size_of_val(&set) + state.token().borrowed_state_bytes()) as u64
        + map.words.allocation_bytes() + set.runs.allocation_bytes());
    let e = optimum::run(&set, q, &ledger, state.token(), || state.request_cancel()).err().unwrap();
    assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    let cap = ledger.snapshot().high_water - 1;
    let limited = ResourceLedger::new(initial.borrowed, initial.exit, cap, cap).unwrap();
    let next = CancellationState::new();
    let e = optimum::run(&set, q, &limited, next.token(), || panic!("预算不足")).err().unwrap();
    assert_eq!(e.code, ErrorCode::BudgetExceeded);
    for book in [ledger, limited] {
        let s = book.snapshot();
        assert_eq!((s.state, s.used, s.pending), (LedgerState::Sealed, s.exit, 0));
    }
    let answer = set.nearest_to(q).unwrap().unwrap();
    let book = optimum::account(&set, Some(&answer), next.token()).unwrap();
    assert_eq!(book.snapshot().borrowed, initial.borrowed + size_of_val(&answer) as u64
        + answer.runs.allocation_bytes());
    book.seal().unwrap();
    let position = answer.infimum_visit().position();
    assert_eq!(answer.locate_with_cancel(position, state.token()).err().unwrap().code, ErrorCode::Cancelled);
    assert!(answer.locate(position).unwrap().is_some());
}
