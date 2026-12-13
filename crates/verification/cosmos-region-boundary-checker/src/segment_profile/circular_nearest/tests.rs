use super::{directions, entry, super::{ClearanceSupport, nearest}};
use crate::region_boolean::WORKING_SET_LIMIT;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_intersection::ArcDirection::Counterclockwise;
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_region_boundary::{arc_profile::{self, CircleTraversal, CircularSource, Query}, foot_coordinate};
use cosmos_runtime::{BudgetedScratch, LedgerState, ResourceLedger};
use cosmos_support_checker::DirectedFragment::{Arc, Segment};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

fn lap(target: ClearanceSupport) -> Query {
    let path = CircleTraversal { center:p(0,0),start:p(5,0),direction:Counterclockwise };
    Query::on_path(CircularSource::Traversal(path),target,0).unwrap()
}

#[test]
fn missing_reversed_or_ill_formed_rays_cannot_pass_domain_filtering() {
    let segment = Segment { start:[2,3],end:[2,8] };
    let arc = Arc { center:[4,4],start:[4,1],end:[4,7],direction:Counterclockwise };
    for fragment in [segment,arc] {
        let target = ClearanceSupport::Fragment(fragment);
        let rays = arc_profile::directions(lap(target)).unwrap();
        let verify = |candidate| directions::verify([0,0],target,candidate);
        verify(rays).unwrap();
        verify(rays.map(|v| v.map(|x| 2*x))).unwrap();
        for i in 0..4 {
            for bad in [[0,0],[i64::MIN,1],rays[i].map(|x| -x)] {
                let mut changed = rays;
                changed[i] = bad;
                assert_eq!(verify(changed).unwrap_err().code,ErrorCode::CandidateRejected);
            }
        }
    }
}

#[test]
fn six_position_ranking_rejects_false_or_missing_ties() {
    let d = [1,2,3,1,5,1];
    let verify = |mask| nearest::winners(6,mask,|i,j| Ok(d[i].cmp(&d[j])));
    verify(0b101001).unwrap();
    for mask in [0b001001,0b101011,0b111111,0b1000000] {
        assert_eq!(verify(mask).unwrap_err().code,ErrorCode::CandidateRejected);
    }
}

#[test]
fn same_direction_at_different_scales_remains_equal_over_two_dependent_roots() {
    use cosmos_region_boundary::ClearanceFootKind::Radial;
    let token = CancellationToken::empty();
    let ledger = ResourceLedger::new(0,entry::controls(0).unwrap(),WORKING_SET_LIMIT,WORKING_SET_LIMIT).unwrap();
    let circle = ClearanceSupport::Circle { center:p(1,1),through:p(1,5) };
    let features = [(circle,Radial);2];
    let count = foot_coordinate::circular_distance_words().unwrap();
    let mut scratch = BudgetedScratch::try_allocate_filled(&ledger,count,0u32,token).unwrap();
    let compare = |rays,words: &mut [u32]| {
        foot_coordinate::compare_directions([0,0],25,rays,features,words,token)
    };
    let rays = [[1,2],[1_000_000_000,2_000_000_000]];
    assert_eq!(compare(rays,scratch.as_mut_slice()).unwrap(),core::cmp::Ordering::Equal);
    assert!(compare(rays,&mut scratch.as_mut_slice()[..16]).is_err());
    let invalid = [[1,2],[i64::MIN,0]];
    assert_eq!(compare(invalid,scratch.as_mut_slice()).unwrap_err().code,ErrorCode::ContractMismatch);
    drop(scratch);
    ledger.seal().unwrap();
}

#[test]
fn failure_and_late_cancellation_seal_after_the_last_comparison() {
    let query = lap(ClearanceSupport::Point(p(1,1)));
    let state = CancellationState::new();
    let token = state.token();
    let borrowed = token.borrowed_state_bytes() as u64;
    let fixed = entry::controls(0).unwrap();
    let limit = borrowed+fixed+1024*1024;
    let limited = ResourceLedger::new(borrowed,fixed,limit,limit).unwrap();
    let err = entry::run(query,&limited,token,|| panic!("不得提交")).err().unwrap();
    assert_eq!(err.code,ErrorCode::BudgetExceeded);
    let book = ResourceLedger::new(borrowed,fixed,WORKING_SET_LIMIT,WORKING_SET_LIMIT).unwrap();
    let err = entry::run(query,&book,token,|| {
        assert!(book.snapshot().high_water > limit);
        assert_eq!(book.snapshot().state,LedgerState::Sealed);
        state.request_cancel();
    }).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    for snapshot in [limited.snapshot(),book.snapshot()] {
        assert_eq!(snapshot.state,LedgerState::Sealed);
        assert_eq!((snapshot.used,snapshot.pending),(snapshot.exit,0));
    }
}
