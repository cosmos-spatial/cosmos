use super::super::sources::{self,Rank};
use super::{among, ranking::Ranking, super::ClearanceSupport};
use super::super::screen::Screen;
use crate::region_boolean::WORKING_SET_LIMIT;
use core::mem::size_of_val;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_runtime::{LedgerState, ResourceLedger};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

fn book(targets: &[ClearanceSupport], token: CancellationToken<'_>, limit: u64) -> ResourceLedger {
    let borrowed = (size_of_val(targets)+token.borrowed_state_bytes()) as u64;
    ResourceLedger::new(borrowed,among::controls(0).unwrap(),limit,limit).unwrap()
}

#[test]
fn each_source_must_appear_exactly_when_it_attains_the_same_minimum() {
    let source = [p(0,0),p(8,0)];
    let targets = [p(1,2),p(2,1),p(4,-1),p(4,-1)].map(ClearanceSupport::Point);
    let token = CancellationToken::empty();
    let ledger = book(&targets,token,WORKING_SET_LIMIT);
    let screen = Screen::new(source,&targets,token).unwrap();
    let mut rank = Ranking::new(source,&targets,&ledger,token).unwrap();
    sources::verify(&mut rank,&screen,&[1,2,3],token).unwrap();
    for wrong in [&[][..],&[0],&[0,1,2,3],&[1,3],&[2,3],&[1,1,2,3],&[1,3,2],&[1,2,4],&[u32::MAX]] {
        assert_eq!(sources::verify(&mut rank,&screen,wrong,token).unwrap_err().code,ErrorCode::CandidateRejected);
    }
    drop(rank);
    ledger.seal().unwrap();
}

#[test]
fn a_full_batch_of_repeated_ties_keeps_only_the_indices_under_a_small_budget() {
    let source = [p(0,0),p(10,0)];
    let targets = [ClearanceSupport::Point(p(4,1));256];
    let token = CancellationToken::empty();
    let ledger = book(&targets,token,512*1024);
    let hits = among::publish(source,&targets,256,&ledger,token,|| {}).unwrap().unwrap();
    assert!(hits.iter().map(|entry| entry.0).eq(0..256));
    let snapshot = ledger.snapshot();
    assert_eq!((snapshot.state,snapshot.pending),(LedgerState::ClosedWithResult,0));
    assert!(snapshot.used >= snapshot.exit + 256 * core::mem::size_of::<u32>() as u64);
}

#[test]
fn an_exact_radical_tie_uses_the_large_scratch_only_for_cross_target_ordering() {
    // 静止源到两个圆的最短距离均为 5×10⁸√2。单对无需任何跨来源消根。
    let source = [p(0,0);2];
    let targets = [1_000_000_000,750_000_000].map(|n| ClearanceSupport::Circle {
        center:p(n,n), through:p(500_000_000,500_000_000),
    });
    let state = CancellationState::new();
    let token = state.token();
    for t in targets.chunks(1) {
        let small = book(t,token,512*1024);
        let hits = among::publish(source,t,1,&small,token,|| {}).unwrap().unwrap();
        assert_eq!(hits.len(),1);
    }
    let limited = book(&targets,token,512*1024);
    let err = among::publish(source,&targets,2,&limited,token,|| panic!("不得提交")).err().unwrap();
    assert_eq!(err.code,ErrorCode::BudgetExceeded);
    let full = book(&targets,token,WORKING_SET_LIMIT);
    let hits = among::publish(source,&targets,2,&full,token,|| {}).unwrap().unwrap();
    assert!(hits.iter().map(|entry| entry.0).eq([0,1]));
    assert!(full.snapshot().high_water > 512*1024);
    drop(hits);
    let ledger = book(&targets,token,WORKING_SET_LIMIT);
    let err = among::publish(source,&targets,2,&ledger,token,|| state.request_cancel()).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    for snapshot in [limited.snapshot(),ledger.snapshot()] {
        assert_eq!(snapshot.state,LedgerState::Sealed);
        assert_eq!((snapshot.used,snapshot.pending),(snapshot.exit,0));
    }
}

#[test]
fn strict_exclusion_rejects_a_remote_reference_and_a_false_tail_but_keeps_boundary_ties() {
    let path = [p(0,0);2];
    let targets = [p(4,0),p(1,1),p(-1,1),p(2,0)].map(ClearanceSupport::Point);
    let token = CancellationToken::empty();
    let screen = Screen::new(path,&targets,token).unwrap();
    // U=2，向上取整距离再平方会漏掉最后一个可严格排除的来源。
    for (i,far) in [true,false,false,true].into_iter().enumerate() {
        assert_eq!(screen.excludes(i).unwrap(),far);
    }
    let ledger = book(&targets,token,WORKING_SET_LIMIT);
    let mut rank = Ranking::new(path,&targets,&ledger,token).unwrap();
    sources::verify(&mut rank,&screen,&[1,2],token).unwrap();
    for wrong in [&[0,1,2][..],&[1,2,3],&[1],&[2]] {
        assert_eq!(sources::verify(&mut rank,&screen,wrong,token).unwrap_err().code,ErrorCode::CandidateRejected);
    }
    drop(rank);
    ledger.seal().unwrap();
}
