use super::{ClearanceMap, ClearanceObstacle, ClearanceSupport, locate, publish_segment_obstacle_map, states};
use super::super::ClearanceParameter;
use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_runtime::{LedgerState, ResourceLedger};

fn sample() -> ClearanceMap {
    let point = |x| Point::try_from_i32(RawPoint32::new(x, 0)).unwrap();
    let path = [0, 2].map(point);
    let targets = [1, 1, 2].map(|x| ClearanceObstacle {
        support: ClearanceSupport::Point(point(x)), threshold_nm: 0,
    });
    publish_segment_obstacle_map(path, &targets, CancellationToken::empty(), 0).unwrap()
}

#[test]
fn a_false_hit_or_wrong_neighbor_is_not_a_location() {
    let event = |i: usize| Ok(i.cmp(&1));
    let gap = |i: usize| Ok(if i < 2 { Less } else { Greater });
    locate::verify(3, 1, true, event).unwrap();
    locate::verify(3, 1, false, gap).unwrap();
    for bad in [
        locate::verify(3, 1, false, event), locate::verify(3, 0, false, event),
        locate::verify(3, 1, true, gap), locate::verify(3, 0, false, gap),
        locate::verify(3, 2, false, gap), locate::verify(3, usize::MAX, true, event),
    ] {
        assert_eq!(bad.unwrap_err().code, ErrorCode::CandidateRejected);
    }
    assert_eq!(event(1).unwrap(), Equal);
}

#[test]
fn reverse_verification_rejects_equal_counts_with_exchanged_ids() {
    let map = sample();
    let pos = map.locate(ClearanceParameter::from_ratio(1, 2).unwrap()).unwrap();
    let ledger = ResourceLedger::new(0, 0, 1024, 1024).unwrap();
    let check = |data: &[u8]| states::verify(pos, data, &ledger, CancellationToken::empty());
    check(&[1, 1, 2]).unwrap();
    for wrong in [&[2, 1, 1][..], &[1, 1], &[1, 1, 3]] {
        assert_eq!(check(wrong).unwrap_err().code, ErrorCode::CandidateRejected);
    }
    ledger.seal().unwrap();
}

#[test]
fn state_budget_and_commit_cancel_never_release_a_partial_table() {
    let map = sample();
    let pos = map.locate(ClearanceParameter::from_ratio(1, 3).unwrap()).unwrap();
    let token = CancellationState::new();
    let fixed = states::controls::<[Point; 2]>().unwrap();
    let borrowed = locate::borrowed(&map, token.token()).unwrap();
    let new = |extra| {
        let limit = fixed + borrowed + extra;
        ResourceLedger::new(borrowed, fixed, limit, limit).unwrap()
    };
    let limited = new(3);
    let err = states::publish(pos, &limited, token.token(), || panic!("不应提交")).err().unwrap();
    assert_eq!(err.code, ErrorCode::BudgetExceeded);
    let full = new(65_536);
    let err = states::publish(pos, &full, token.token(), || {
        assert!(full.snapshot().used > full.snapshot().exit);
        token.request_cancel();
    }).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    for b in [limited.snapshot(), full.snapshot()] {
        assert_eq!(b.state, LedgerState::Sealed);
        assert_eq!((b.used, b.pending), (b.exit, 0));
    }
}
