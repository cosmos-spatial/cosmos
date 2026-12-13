use super::{check, entry};
use super::super::ClearanceSupport;
use crate::region_boolean::WORKING_SET_LIMIT;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_region_boundary::segment_profile::{self, Query};
use cosmos_runtime::{LedgerState, ResourceLedger};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

#[test]
fn missing_displaced_or_spurious_stationary_points_fail_even_when_sorted() {
    let path = [p(0,0),p(8,0)];
    let q = Query::from_support(path,ClearanceSupport::Point(p(3,1)),0).unwrap();
    let mut list = segment_profile::landmarks(q).unwrap();
    let check = |items: &_| check::samples(q,items,CancellationToken::empty());
    check(&list).unwrap();
    for (len,n) in [
        (2,[0,64,0,0,0]), (3,[0,25,64,0,0]), (4,[0,24,35,64,0]),
        (3,[0,i128::MAX,64,0,0]), (4,[0,24,24,64,0]), (6,[0;5]),
    ] {
        list.len = len;
        list.n = n;
        assert_eq!(check(&list).err().unwrap().code,ErrorCode::CandidateRejected);
    }
}

#[test]
fn missing_ties_false_ties_and_a_worse_witness_are_rejected() {
    let distances = [5,1,2,1,4];
    let check = |mask| check::winners(5,mask,|i,j| Ok(distances[i].cmp(&distances[j])));
    check(0b01010).unwrap();
    for mask in [0,0b00010,0b01000,0b01110,0b00100,0b101010] {
        assert_eq!(check(mask).unwrap_err().code,ErrorCode::CandidateRejected);
    }
}

#[test]
fn large_projection_needs_the_algebraic_scratch_and_releases_it_before_commit() {
    let m = 1_000_000_000;
    let path = [p(-m,-m),p(m,m)];
    let query = Query::from_support(path,ClearanceSupport::Point(p(1,0)),0).unwrap();
    let state = CancellationState::new();
    let token = state.token();
    let borrowed = token.borrowed_state_bytes() as u64;
    let control = entry::controls(0).unwrap();
    let limit = 512 * 1024;
    let small = ResourceLedger::new(borrowed,control,limit,limit).unwrap();
    let light = Query::from_support([p(-2,0),p(2,0)],ClearanceSupport::Point(p(1,1)),0).unwrap();
    let fits = ResourceLedger::new(borrowed,control,limit,limit).unwrap();
    entry::run(light,&fits,token,|| {}).unwrap();
    let error = entry::run(query,&small,token,|| panic!("不得提交")).err().unwrap();
    assert_eq!(error.code,ErrorCode::BudgetExceeded);
    let ledger = ResourceLedger::new(borrowed,control,WORKING_SET_LIMIT,WORKING_SET_LIMIT).unwrap();
    let error = entry::run(query,&ledger,token,|| {
        assert!(ledger.snapshot().high_water > limit);
        assert_eq!(ledger.snapshot().state,LedgerState::Sealed);
        state.request_cancel();
    }).err().unwrap();
    assert_eq!((error.code,error.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    for book in [fits.snapshot(),small.snapshot(),ledger.snapshot()] {
        assert_eq!(book.state,LedgerState::Sealed);
        assert_eq!((book.used,book.pending),(book.exit,0));
    }
}
