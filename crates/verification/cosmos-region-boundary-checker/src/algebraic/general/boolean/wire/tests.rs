use super::*;
use crate::{publish_round_union,segment_profile::{ClearanceSupport,RoundSupport}};
use cosmos_foundation::{CancellationState,ErrorCode};
use cosmos_intersection::ContourClosure;
use cosmos_pointset_checker::{Point,RawPoint32};
use cosmos_runtime::LedgerState;
use cosmos_support_checker::{DirectedContour,DirectedFragment,publish_integer_support};

const CANCEL:CancellationToken<'static> = CancellationToken::empty();

fn mixed() -> (PublishedSupport,PublishedAlgebraicRegion) {
    let segments = [0,5].map(|y| DirectedFragment::Segment { start:[-8,y],end:[8,y] });
    let rows = segments.each_ref().map(|e| DirectedContour {
        fragments:core::slice::from_ref(e),closure:ContourClosure::Open,
    });
    let wire = publish_integer_support(&rows,CANCEL,0).unwrap();
    let p = Point::try_from_i32(RawPoint32::new(0,0)).unwrap();
    let disk = RoundSupport { support:ClearanceSupport::Point(p),diameter_nm:10 };
    (wire,publish_round_union(&[disk],CANCEL,0).unwrap())
}

#[test]
fn changed_split_and_wrong_roles_or_selected_strata_are_rejected() {
    let (wire,r) = mixed();
    let input = Input::Algebraic(&r);
    let ledger = budget(&wire,&r,CANCEL,0,WORKING_SET_LIMIT).unwrap();
    {
        let mut g = Geometry::new(&ledger,CANCEL).unwrap();
        let (f,split) = source::stage_wire(&mut g,input,&wire,&ledger).unwrap();
        source::verify_wire(&mut g,&f,split,input,&wire).unwrap();
        let e = source::verify_wire(&mut g,&f,split-1,input,&wire).unwrap_err();
        assert_eq!(e.code,ErrorCode::CandidateRejected);
        let a = Arrangement::construct_published(&mut g,&f,split,&ledger).unwrap();
        let mut d = check::embedding_pair(&mut g,&f,&a,split,&ledger).unwrap();
        let delta = |i:usize| [d.as_slice()[i][0]];
        let c = Coverage::build_with(&mut g,&f,&a,&ledger,0b10,delta).unwrap();
        c.verify_with(&mut g,&a,&f,&ledger,|[v]| v,[1],delta).unwrap();
        let mut s = strata::select(&a,&c,d.as_slice(),Mode::Ordinary,&ledger,CANCEL).unwrap();
        let verify = |roles:&[[i64;2]],result:&strata::Selected<'_>| {
            strata::verify(&a,&c,roles,split,Mode::Ordinary,result,&ledger,CANCEL)
        };
        verify(d.as_slice(),&s).unwrap();
        for id in 0..a.atoms.len() {
            s.curves.as_mut_slice()[id] ^= true;
            assert_eq!(verify(d.as_slice(),&s).unwrap_err().code,ErrorCode::CandidateRejected);
            s.curves.as_mut_slice()[id] ^= true;
        }
        for id in 0..a.vertices.len() {
            s.points.as_mut_slice()[id] ^= true;
            assert_eq!(verify(d.as_slice(),&s).unwrap_err().code,ErrorCode::CandidateRejected);
            s.points.as_mut_slice()[id] ^= true;
        }
        let changed = d.as_mut_slice().iter_mut().find(|row| row[1]!=0).unwrap();
        changed.swap(0,1);
        assert_eq!(verify(d.as_slice(),&s).unwrap_err().code,ErrorCode::CandidateRejected);
    }
    ledger.seal().unwrap();
}

#[test]
fn curves_and_isolated_points_commit_together() {
    let (wire,r) = mixed();
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(&wire,&r,token,0,WORKING_SET_LIMIT).unwrap();
    let out = execute(&wire,&r,Mode::Ordinary,token,&full,|| {}).unwrap();
    assert_eq!((out.area.piece_count(),out.curves.len(),out.points.len()),(0,1,1));
    let bytes = wire.borrowed_bytes().unwrap()+r.borrowed_bytes().unwrap()+token.borrowed_state_bytes() as u64;
    assert_eq!(full.snapshot().borrowed,bytes);
    assert_eq!(full.snapshot().state,LedgerState::ClosedWithResult);
    let peak = full.snapshot().high_water;
    let low = budget(&wire,&r,token,0,peak-1).unwrap();
    let e = execute(&wire,&r,Mode::Ordinary,token,&low,|| panic!("预算不足时不得提交")).err().unwrap();
    assert_eq!(e.code,ErrorCode::BudgetExceeded);
    let stop = budget(&wire,&r,token,0,peak).unwrap();
    let e = execute(&wire,&r,Mode::Ordinary,token,&stop,|| state.request_cancel()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water,peak);
    for s in [low.snapshot(),stop.snapshot()] {
        assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
    }
    std::println!("线面普通交两份结果受控峰值 {peak} 字节");
}
