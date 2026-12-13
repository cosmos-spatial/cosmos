use super::{RouteDomain, RouteParameter, RoutePiece, RoutePosition, entry, intervals, locate, query};
use crate::segment_profile::{ClearanceCondition, ClearanceObstacle, ClearanceParameter, map::Coordinate};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_region_boundary::ClearanceSupport;
use cosmos_runtime::{LedgerState, ResourceLedger};

fn example() -> ([RoutePiece; 2], ClearanceObstacle) {
    let [a, b] = [-2, 2].map(|x| Point::try_from_i32(RawPoint32::new(x, 0)).unwrap());
    let target = ClearanceObstacle { support: ClearanceSupport::Point(Point::default()), threshold_nm: 1 };
    ([RoutePiece::Line([a, b]), RoutePiece::Line([b, a])], target)
}

#[test]
fn reject_the_wrong_pass_and_a_virtual_left_endpoint() {
    let (pieces, obstacle) = example();
    let token = CancellationToken::empty();
    let profile = entry::publish_route_clearance_profile(&pieces, RouteDomain::Loop, obstacle, token, 0).unwrap();
    let book = ResourceLedger::new(0, 0, 1_000_000, 1_000_000).unwrap();
    let mut space = cosmos_runtime::BudgetedScratch::try_allocate_filled(
        &book, ClearanceParameter::words().unwrap(), 0u32, token,
    ).unwrap();
    let mut check = |piece, numerator, index, event| {
        let parameter = RouteParameter::Line(ClearanceParameter::from_ratio(numerator, 8).unwrap());
        locate::verify(&profile, RoutePosition { piece, parameter }, index, event, space.as_mut_slice(), token)
    };
    assert_eq!(profile.len(), 6);
    assert_eq!(check(0, 2, 1, true).unwrap().0, 1);
    assert_eq!(check(1, 7, 5, false).unwrap().0, 5);
    assert_eq!(check(1, 8, 6, true).unwrap().0, 0);
    for (piece, numerator, index, point) in [
        (0, 2, 4, true), (1, 7, 2, false), (1, 8, 5, false),
        (1, 7, 6, false), (0, 0, 6, true), (1, 8, 0, true), (0, 2, usize::MAX, false),
    ] {
        assert_eq!(check(piece, numerator, index, point).unwrap_err().code, ErrorCode::CandidateRejected);
    }
    drop(space);
    book.seal().unwrap();
}

#[test]
fn reject_a_split_run_a_missing_wrap_or_a_false_endpoint() {
    let (pieces, obstacle) = example();
    let token = CancellationToken::empty();
    let profile = entry::publish_route_clearance_profile(&pieces, RouteDomain::Loop, obstacle, token, 0).unwrap();
    let verify = |words: &[u64], n| intervals::frozen(&profile, ClearanceCondition::AtLeast, words, n, token);
    verify(&[0, 2, 4, 8, 10, 11], 12).unwrap();
    for v in [
        &[0, 2, 4, 5, 6, 8, 10, 11][..], &[0, 2, 4, 8, 10, 10],
        &[0, 3, 4, 8, 10, 11], &[0, 2, 4, 8, 9, 11], &[0, 2, 4, 8, 10],
    ] {
        assert_eq!(verify(v, 12).unwrap_err().code, ErrorCode::CandidateRejected);
    }
    assert_eq!(verify(&[0, 2, 4, 8, 10, 10], 11).unwrap_err().code, ErrorCode::CandidateRejected);
}

#[test]
fn original_path_and_allocation_are_counted_even_at_commit_cancellation() {
    let (pieces, obstacle) = example();
    let token = CancellationToken::empty();
    let profile = entry::publish_route_clearance_profile(&pieces, RouteDomain::Loop, obstacle, token, 0).unwrap();
    let state = CancellationState::new();
    let borrowed = query::borrowed(&profile, state.token()).unwrap();
    assert_eq!(borrowed, profile.cost().result_allocation_bytes + (
        core::mem::size_of_val(&profile) + core::mem::size_of_val(&pieces)
        + state.token().borrowed_state_bytes()) as u64);
    let controls = query::controls().unwrap();
    let total = borrowed + controls;
    let limited = ResourceLedger::new(borrowed, controls, total, total).unwrap();
    let cancelled = ResourceLedger::new(borrowed, controls, total + 4096, total + 4096).unwrap();
    let rule = ClearanceCondition::AtLeast;
    let fail = query::run(&profile, rule, &limited, state.token(), || panic!("预算不足")).err().unwrap();
    assert_eq!(fail.code, ErrorCode::BudgetExceeded);
    let fail = query::run(&profile, rule, &cancelled, state.token(), || state.request_cancel()).err().unwrap();
    assert_eq!((fail.code, fail.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    for ledger in [limited, cancelled] {
        let s = ledger.snapshot();
        assert_eq!((s.state, s.used, s.pending), (LedgerState::Sealed, s.exit, 0));
    }
    assert_eq!(profile.feasible(rule).unwrap().len(), 2);
}
