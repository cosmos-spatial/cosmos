use super::*;
use crate::{publish_round_union,segment_profile::{ClearanceSupport,RoundSupport}};
use cosmos_foundation::{CancellationState,ErrorCode};
use cosmos_pointset_checker::RawPoint32;
use cosmos_runtime::LedgerState;

const CANCEL:CancellationToken<'static> = CancellationToken::empty();

fn p(x:i32,y:i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

fn disk() -> PublishedAlgebraicRegion {
    let pad = RoundSupport { support:ClearanceSupport::Point(p(0,0)),diameter_nm:10 };
    publish_round_union(&[pad],CANCEL,0).unwrap()
}

#[test]
fn an_off_circle_shared_cut_must_be_rejected_before_any_spatial_index() {
    let (area,empty) = (disk(),PublishedAlgebraicRegion::empty());
    let inputs = [Input::Algebraic(&area),Input::Algebraic(&empty)];
    let index = super::super::published_region_connectivity(inputs[0],CANCEL,0).unwrap();
    let queries = [p(0,5)];
    let ledger = budget(&index,&queries,CANCEL,0,WORKING_SET_LIMIT).unwrap();
    {
        let mut g = Geometry::new(&ledger,CANCEL).unwrap();
        let (mut f,split) = source::stage(&mut g,inputs,&ledger).unwrap();
        source::verify(&mut g,&f,split,inputs).unwrap();
        axes::check_support(&mut g,&f).unwrap();
        let north = [g.integer(0).unwrap(),g.integer(5).unwrap()];
        let bad = [north[0],g.integer(4).unwrap()];
        let mut changed = 0;
        for part in f.pieces.as_mut_slice() {
            for end in &mut part.endpoints {
                if g.cmp_point(*end,north).unwrap()==Ordering::Equal {
                    *end = bad;
                    changed += 1;
                }
            }
        }
        assert_eq!(changed,2);
        assert_eq!(axes::check_support(&mut g,&f).unwrap_err().code,ErrorCode::CandidateRejected);
    }
    ledger.seal().unwrap();
}

#[test]
fn wrong_location_and_valid_but_unrelated_piece_and_missing_incidence_are_rejected() {
    let (area,empty) = (disk(),PublishedAlgebraicRegion::empty());
    let inputs = [Input::Algebraic(&area),Input::Algebraic(&empty)];
    let index = super::super::published_region_connectivity(inputs[0],CANCEL,0).unwrap();
    let queries = [p(0,0),p(-8,0),p(0,5),p(5,0)];
    let ledger = budget(&index,&queries,CANCEL,0,WORKING_SET_LIMIT).unwrap();
    {
        let mut g = Geometry::new(&ledger,CANCEL).unwrap();
        let (f,split) = source::stage(&mut g,inputs,&ledger).unwrap();
        source::verify(&mut g,&f,split,inputs).unwrap();
        axes::check_support(&mut g,&f).unwrap();
        let grid = Grid::build(&mut g,&f,&queries,&ledger).unwrap();
        grid.check(&mut g,&f,&queries).unwrap();
        let mut draft = encode::draft(&mut g,&f,&index,&grid,&ledger).unwrap();
        let mut check = |words:&[u32]| verify::check(&mut g,&f,&index,&grid,words,&ledger);
        check(draft.as_slice()).unwrap();
        let base = queries.len()*3+1;
        assert_eq!(draft.len(),base+3);
        let opposite = 1-draft.as_slice()[base];
        for (pos,value) in [(0,1),(1,0),(2,1),(4,1),(5,2),(9,0),(base,opposite),(base+1,1)] {
            let saved = draft.as_slice()[pos];
            draft.as_mut_slice()[pos] = value;
            assert_eq!(check(draft.as_slice()).unwrap_err().code,ErrorCode::CandidateRejected);
            draft.as_mut_slice()[pos] = saved;
        }
        draft.as_mut_slice()[base-1] = 2;
        assert_eq!(check(&draft.as_slice()[..base+2]).unwrap_err().code,ErrorCode::CandidateRejected);
    }
    ledger.seal().unwrap();
}

#[test]
fn batch_borrows_exactly_one_index_and_points_and_recovers_on_both_failures() {
    let area = disk();
    let index = super::super::published_region_connectivity(Input::Algebraic(&area),CANCEL,0).unwrap();
    let queries = [p(0,5),p(5,0),p(-8,0),p(1,1),p(5,0)];
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(&index,&queries,token,0,WORKING_SET_LIMIT).unwrap();
    let hits = execute(&index,&queries,token,&full,|| {}).unwrap();
    assert_eq!(hits.get(1),hits.get(4));
    let bytes = area.borrowed_bytes().unwrap()+index.words.as_ref().unwrap().allocation_bytes()
        +(size_of_val(&index)+size_of_val(&queries)+token.borrowed_state_bytes()) as u64;
    assert_eq!(full.snapshot().borrowed,bytes);
    assert_eq!(full.snapshot().state,LedgerState::ClosedWithResult);
    let peak = full.snapshot().high_water;
    let low = budget(&index,&queries,token,0,peak-1).unwrap();
    let e = execute(&index,&queries,token,&low,|| panic!("不得提交")).err().unwrap();
    assert_eq!(e.code,ErrorCode::BudgetExceeded);
    let stop = budget(&index,&queries,token,0,peak).unwrap();
    let e = execute(&index,&queries,token,&stop,|| state.request_cancel()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water,peak);
    for s in [low.snapshot(),stop.snapshot()] {
        assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
    }
    std::println!("批量分量定位受控峰值 {peak} 字节");
}
