use super::{RouteDomain, RoutePiece, RoutePosition, budget, confirm, run};
use super::super::entry;
use crate::segment_profile::{ClearanceCondition, ClearanceObstacle, ClearanceParameter, RouteParameter};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_region_boundary::ClearanceSupport;
use cosmos_runtime::{LedgerState, ResourceLedger};

fn p(x: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, 0)).unwrap() }
fn at(piece: u32, n: u32) -> RoutePosition {
    RoutePosition { piece, parameter: RouteParameter::Line(ClearanceParameter::from_ratio(n, 1).unwrap()) }
}
fn obstacle() -> ClearanceObstacle {
    ClearanceObstacle { support: ClearanceSupport::Point(p(0)), threshold_nm: 2 }
}

#[test]
fn a_feasible_later_component_is_not_a_witness_for_the_first() {
    let pieces = [RoutePiece::Line([p(-6), p(6)])];
    let token = CancellationToken::empty();
    let map = entry::publish_route_clearance_profile(&pieces, RouteDomain::Travel, obstacle(), token, 0).unwrap();
    let set = map.feasible(ClearanceCondition::AtLeast).unwrap();
    let ledger = budget(&set, token).unwrap();
    assert_eq!(set.len(), 2);
    assert!(set.locate(at(0, 1)).unwrap().is_some());
    confirm(&set, [0, 2], at(0, 0), &ledger, token).unwrap();
    let e = confirm(&set, [0, 2], at(0, 1), &ledger, token).err().unwrap();
    assert_eq!(e.code, ErrorCode::CandidateRejected);
    ledger.seal().unwrap();
}

#[test]
fn the_return_of_a_single_stationary_loop_is_not_the_departure_parameter() {
    let pieces = [RoutePiece::Line([p(4); 2])];
    let token = CancellationToken::empty();
    let map = entry::publish_route_clearance_profile(&pieces, RouteDomain::Loop, obstacle(), token, 0).unwrap();
    let set = map.feasible(ClearanceCondition::AtLeast).unwrap();
    let ledger = budget(&set, token).unwrap();
    assert_eq!(map.len(), 1);
    assert_eq!(set.locate(at(0, 1)).unwrap().unwrap().group_index(), 0);
    let e = confirm(&set, [0, 1], at(0, 1), &ledger, token).err().unwrap();
    assert_eq!(e.code, ErrorCode::CandidateRejected);
    ledger.seal().unwrap();
    let result = set.simplest_ratio(0, 1).unwrap().unwrap();
    let RouteParameter::Line(t) = result.position().parameter else { panic!("应为直段") };
    assert_eq!((t.parts().offset, t.parts().denominator), (0, 1));
}

#[test]
fn the_sample_and_lookup_use_one_ledger_and_do_not_survive_late_cancellation() {
    let pieces = [RoutePiece::Line([p(-6), p(6)])];
    let stop = CancellationState::new();
    let token = stop.token();
    let map = entry::publish_route_clearance_profile(&pieces, RouteDomain::Travel, obstacle(), token, 0).unwrap();
    let set = map.feasible(ClearanceCondition::StrictlyLess).unwrap();
    let ledger = budget(&set, token).unwrap();
    let initial = ledger.snapshot();
    assert_eq!(initial.borrowed, map.cost().result_allocation_bytes + set.runs.allocation_bytes()
        + (core::mem::size_of_val(&map) + core::mem::size_of_val(&pieces)
        + core::mem::size_of_val(&set) + token.borrowed_state_bytes()) as u64);
    let limit = initial.borrowed + initial.exit;
    let empty = ResourceLedger::new(initial.borrowed, initial.exit, limit, limit).unwrap();
    let e = run(&set, 0, 2, &empty, token, || panic!("额度不足不得提交")).err().unwrap();
    assert_eq!(e.code, ErrorCode::BudgetExceeded);
    let e = run(&set, 0, 2, &ledger, token, || {
        assert_eq!(ledger.snapshot().state, LedgerState::Sealed);
        stop.request_cancel();
    }).err().unwrap();
    assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    for snapshot in [ledger.snapshot(), empty.snapshot()] {
        assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, snapshot.exit, 0));
    }
}
