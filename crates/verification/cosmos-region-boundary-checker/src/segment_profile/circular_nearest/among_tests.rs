use super::{among, ranking::Ranking, super::{ClearanceSupport, sources::{self, Rank}}};
use super::super::screen::Screen;
use crate::region_boolean::WORKING_SET_LIMIT;
use core::mem::size_of_val;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_intersection::ArcDirection::Counterclockwise;
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_region_boundary::{arc_profile::{CircleTraversal,CircularSource},foot_coordinate};
use cosmos_runtime::{LedgerState,ResourceLedger};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

fn source() -> CircularSource {
    CircularSource::Traversal(CircleTraversal { center:p(0,0),start:p(5,0),direction:Counterclockwise })
}

fn book(targets: &[ClearanceSupport], token: CancellationToken<'_>, limit: u64) -> ResourceLedger {
    let borrowed = (size_of_val(targets)+token.borrowed_state_bytes()) as u64;
    ResourceLedger::new(borrowed,among::controls(0).unwrap(),limit,limit).unwrap()
}

#[test]
fn circular_rank_rejects_a_wrong_reference_and_incomplete_zero_ties() {
    let targets = [p(2,1),p(3,4),p(-5,0),p(3,4)].map(ClearanceSupport::Point);
    let token = CancellationToken::empty();
    let ledger = book(&targets,token,WORKING_SET_LIMIT);
    let screen = Screen::new(source(),&targets,token).unwrap();
    let mut rank = Ranking::new(source(),&targets,&ledger,token).unwrap();
    sources::verify(&mut rank,&screen,&[1,2,3],token).unwrap();
    for wrong in [&[0][..],&[1,3],&[2,3],&[1,2,4],&[1,2,2,3],&[2,1,3]] {
        assert_eq!(sources::verify(&mut rank,&screen,wrong,token).unwrap_err().code,ErrorCode::CandidateRejected);
    }
    drop(rank);
    ledger.seal().unwrap();
}

#[test]
fn zero_contacts_fit_before_growth_but_positive_ranking_needs_a_larger_table() {
    let state = CancellationState::new();
    let token = state.token();
    let zero = [p(3,4),p(-5,0),p(0,-5)].map(ClearanceSupport::Point);
    let positive = [p(7,1),p(3,4),p(7,1)].map(ClearanceSupport::Point);
    let extra = 1024*1024;
    let limit = among::controls(0).unwrap()+extra;
    let small = book(&zero,token,limit);
    let answer = among::publish(source(),&zero,3,&small,token,|| {}).unwrap().unwrap();
    assert!(answer.iter().map(|entry| entry.0).eq(0..3));
    assert_eq!(small.snapshot().state,LedgerState::ClosedWithResult);
    drop(answer);
    let limited = book(&positive,token,limit);
    let err = among::publish(source(),&positive,3,&limited,token,|| panic!("不能提交")).err().unwrap();
    assert_eq!(err.code,ErrorCode::BudgetExceeded);
    let normal = book(&positive,token,WORKING_SET_LIMIT);
    let answer = among::publish(source(),&positive,3,&normal,token,|| {}).unwrap().unwrap();
    assert!(answer.iter().map(|entry| entry.0).eq([1]));
    let charges = normal.snapshot();
    let distance = 4*foot_coordinate::circular_distance_words().unwrap() as u64;
    // 两份同时存活的数值区会超过此界。原号、共享头、申请和对齐的总量远小于 64 KiB。
    assert!(charges.high_water <= charges.exit+charges.borrowed+distance+65536);
    let ledger = book(&positive,token,WORKING_SET_LIMIT);
    let err = among::publish(source(),&positive,3,&ledger,token,|| state.request_cancel()).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    for b in [limited.snapshot(),ledger.snapshot()] {
        assert_eq!((b.state,b.used,b.pending),(LedgerState::Sealed,b.exit,0));
    }
}

#[test]
fn a_late_contact_excludes_strictly_remote_targets_before_allocating_the_distance_table() {
    let token = CancellationToken::empty();
    let mut targets = [ClearanceSupport::Point(p(100,100));64];
    targets[62] = ClearanceSupport::Point(p(5,0));
    targets[63] = ClearanceSupport::Point(p(3,4));
    let ledger = book(&targets,token,among::controls(0).unwrap()+1024*1024);
    let hits = among::publish(source(),&targets,64,&ledger,token,|| {}).unwrap().unwrap();
    assert!(hits.iter().map(|item| item.0).eq([62,63]));
}
