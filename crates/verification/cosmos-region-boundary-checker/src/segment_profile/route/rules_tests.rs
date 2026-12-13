use super::{RouteDomain, RoutePiece, locate, margin, margin_check, margin_events, optimum, rules_check};
use super::rules::{account, run};
use crate::segment_profile::{ClearanceObstacle, ClearanceRule::{AtLeast, StrictlyGreater}};
use core::cmp::Ordering::{Equal, Greater, Less};
use core::mem::size_of_val;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_region_boundary::ClearanceSupport;
use cosmos_runtime::{LedgerState, ResourceLedger};

fn sample() -> ([RoutePiece; 2], [ClearanceObstacle; 2]) {
    let p = |x| Point::try_from_i32(RawPoint32::new(x, 0)).unwrap();
    let pieces = [RoutePiece::Line([p(-1), p(0)]), RoutePiece::Line([p(0), p(1)])];
    let targets = [0, 10].map(|x| ClearanceObstacle {
        support: ClearanceSupport::Point(p(x)), threshold_nm: 0,
    });
    (pieces, targets)
}

#[test]
fn wrong_rule_labels_omissions_and_a_different_incoming_piece_are_rejected() {
    for (value, rule, bad) in [(Equal, StrictlyGreater, Equal), (Equal, AtLeast, Less),
        (Greater, AtLeast, Equal), (Less, StrictlyGreater, Greater)] {
        assert_eq!(rules_check::label(value, rule, bad).unwrap_err().code, ErrorCode::CandidateRejected);
    }
    let (pieces, targets) = sample();
    let rules = [StrictlyGreater, AtLeast];
    let cancel = CancellationToken::empty();
    let map = margin::publish_route_margin_profile(&pieces, RouteDomain::Travel, &targets, cancel, 0).unwrap();
    let ledger = account(&map, &rules, None, cancel).unwrap();
    let mut rows = {
        let mut table = margin_events::collect_with_rules(
            &pieces, &targets, Some(&rules), &ledger, cancel,
        ).unwrap();
        let ids = table.order(&ledger, cancel).unwrap();
        margin_check::reduce(&mut table, ids.as_slice(), 2, &ledger, cancel).unwrap()
    };
    let good = [0, 1, 3, 4];
    rules_check::frozen(&map, &rows, &good, cancel).unwrap();
    for bad in [&[0, 4][..], &[0, 1], &[0, 0, 3, 4], &[0, 0, 1, 1, 3, 4]] {
        assert_eq!(rules_check::frozen(&map, &rows, bad, cancel).unwrap_err().code, ErrorCode::CandidateRejected);
    }
    rows.test_block(0)[1].position.piece = 1;
    assert_eq!(rules_check::frozen(&map, &rows, &good, cancel).unwrap_err().code, ErrorCode::CandidateRejected);
    drop(rows);
    ledger.seal().unwrap();
}

#[test]
fn mixed_rules_survive_sampling_and_are_charged_again_when_borrowed() {
    let (pieces, targets) = sample();
    let state = CancellationState::new();
    let rules = [StrictlyGreater, AtLeast];
    let map = margin::publish_route_margin_profile(&pieces, RouteDomain::Travel, &targets, state.token(), 0).unwrap();
    let book = account(&map, &rules, None, state.token()).unwrap();
    let start = book.snapshot();
    let memory = map.words.allocation_bytes() + (size_of_val(&pieces) + size_of_val(&targets)
        + size_of_val(&map) + size_of_val(&rules) + state.token().borrowed_state_bytes()) as u64;
    assert_eq!(start.borrowed, memory);
    let e = run(&map, &rules, None, &book, state.token(), || state.request_cancel()).err().unwrap();
    assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    let cap = book.snapshot().high_water - 1;
    let limited = ResourceLedger::new(start.borrowed, start.exit, cap, cap).unwrap();
    let next = CancellationState::new();
    let e = run(&map, &rules, None, &limited, next.token(), || panic!("已超预算")).err().unwrap();
    assert_eq!(e.code, ErrorCode::BudgetExceeded);
    for item in [book, limited] {
        let s = item.snapshot();
        assert_eq!((s.state, s.used, s.pending), (LedgerState::Sealed, s.exit, 0));
    }
    let set = map.feasible_by_target(&rules).unwrap();
    assert!(set.simplest_ratio(1, 1).unwrap().is_some());
    let expected = memory + set.runs.allocation_bytes() + size_of_val(&set) as u64;
    assert_eq!(locate::base(&map, Some(&set), next.token()).unwrap().0, expected);
    let order = optimum::account(&set, None, next.token()).unwrap();
    assert_eq!(order.snapshot().borrowed, expected);
    order.seal().unwrap();
}
