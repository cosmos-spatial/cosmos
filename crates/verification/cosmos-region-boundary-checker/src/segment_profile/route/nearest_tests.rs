use super::{RouteDomain, RoutePiece, nearest, nearest_check, visit::View};
use crate::segment_profile::{CircleTraversal, ClearanceParameter, ClearancePoint};
use core::mem::size_of_val;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_intersection::ArcDirection;
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_runtime::{LedgerState, ResourceLedger};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn lap() -> RoutePiece {
    RoutePiece::Circle(CircleTraversal {
        center: Point::default(), start: p(1, 0), direction: ArcDirection::Clockwise,
    })
}

#[test]
fn reject_a_missing_anchor_a_false_interior_and_a_wrong_support_class() {
    let pieces = [lap()];
    let token = CancellationToken::empty();
    let check = |words: &[u64], class: u64| nearest_check::verify(
        View { pieces: &pieces, domain: RouteDomain::Travel, reference: p(4, 0), words },
        &[class << 32], token,
    );
    // 径向足点在锚点。展开为独立起讫后编号 0 与 2 都是单点。
    check(&[0, 0, 2, 2], 4).unwrap();
    for words in [&[0, 0][..], &[1, 1], &[0, 2], &[0, 0, 1, 2], &[0, 0, 2, 3]] {
        assert_eq!(check(words, 4).unwrap_err().code, ErrorCode::CandidateRejected);
    }
    assert_eq!(check(&[0, 0, 2, 2], 5).unwrap_err().code, ErrorCode::CandidateRejected);
}

#[test]
fn a_shared_vertex_requires_both_original_winners() {
    let a = p(1, 0);
    let b = p(3, 0);
    let pieces = [RoutePiece::Line([a, b]), RoutePiece::Line([b, a])];
    let view = View {
        pieces: &pieces, reference: p(0, 0), domain: RouteDomain::Loop, words: &[0, 0],
    };
    let token = CancellationToken::empty();
    let winners = [1u64 << 32, (2u64 << 32) + 1];
    nearest_check::verify(view, &winners, token).unwrap();
    for missing in [&winners[1..], &winners[..1]] {
        let e = nearest_check::verify(view, missing, token).unwrap_err();
        assert_eq!(e.code, ErrorCode::CandidateRejected);
    }
}

#[test]
fn ranking_and_route_owners_leave_the_same_ledger_on_failure() {
    let a = p(1, 0);
    let pieces = [RoutePiece::Line([a; 2]), lap()];
    let reference = Point::default();
    let state = CancellationState::new();
    let point = ClearancePoint::on_segment([reference; 2], ClearanceParameter::from_ratio(0, 1).unwrap());
    let book = point.ledger_for(nearest::controls(0).unwrap(), size_of_val(&pieces), state.token()).unwrap();
    let start = book.snapshot();
    assert_eq!(start.borrowed, (size_of_val(&pieces) + state.token().borrowed_state_bytes()) as u64);
    let err = nearest::run(&pieces, RouteDomain::Loop, reference, &book, state.token(), || {
        state.request_cancel()
    }).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    let limit = book.snapshot().high_water - 1;
    let limited = ResourceLedger::new(start.borrowed, start.exit, limit, limit).unwrap();
    let next = CancellationState::new();
    let err = nearest::run(&pieces, RouteDomain::Loop, reference, &limited, next.token(), || {
        panic!("预算不足不应到达提交");
    }).err().unwrap();
    assert_eq!(err.code, ErrorCode::BudgetExceeded);
    for s in [limited.snapshot(), book.snapshot()] {
        assert_eq!((s.state, s.used, s.pending), (LedgerState::Sealed, s.exit, 0));
    }
}
