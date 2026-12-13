use super::*;
use crate::{Disk,publish_round_union,segment_profile::{ClearanceSupport,RoundSupport}};
use cosmos_foundation::{CancellationState,ErrorCode};
use cosmos_pointset_checker::RawPoint32;
use cosmos_runtime::LedgerState;

const CANCEL:CancellationToken<'static> = CancellationToken::empty();

fn disk(x:i32,y:i32,diameter_nm:u32) -> Disk {
    Disk { center:Point::try_from_i32(RawPoint32::new(x,y)).unwrap(),diameter_nm }
}

fn target() -> PublishedAlgebraicRegion {
    let pad = RoundSupport { support:ClearanceSupport::Point(disk(0,0,10).center),diameter_nm:10 };
    publish_round_union(&[pad],CANCEL,0).unwrap()
}

#[test]
fn every_bound_requires_a_witness_and_all_pieces_must_respect_lower_bounds() {
    let (area,empty) = (target(),PublishedAlgebraicRegion::empty());
    let inputs = [Input::Algebraic(&area),Input::Algebraic(&empty)];
    let index = super::super::published_region_connectivity(inputs[0],CANCEL,0).unwrap();
    let qs = [disk(0,0,4),disk(0,0,5),disk(0,0,1),disk(0,0,0),disk(4,3,2),disk(8,0,2)];
    let ledger = disks::budget_for(&index,&qs,CANCEL,0,WORKING_SET_LIMIT,Query::Gaps(3)).unwrap();
    {
        let mut g = Geometry::new(&ledger,CANCEL).unwrap();
        let (f,split) = source::stage(&mut g,inputs,&ledger).unwrap();
        source::verify(&mut g,&f,split,inputs).unwrap();
        axes::check_support(&mut g,&f).unwrap();
        let grid = Grid::expanded(&mut g,&f,&qs,3,&ledger).unwrap();
        grid.check_expanded(&mut g,&f,&qs,3).unwrap();
        let e = grid.check_expanded(&mut g,&f,&qs,2).unwrap_err();
        assert_eq!(e.code,ErrorCode::CandidateRejected);
        // 盘心与载体同心时各片等距。最后一个外盘只有近侧片取得最小距离。
        let kinds = [1,1,1,0,3,5];
        let original = [1,3, 2,2, 3,0, 0,0, 1,0, 1,2];
        let check = |words:&[u32]| gap_check::verify(&g,&f,&grid,&qs,&kinds,words,3,&ledger);
        check(&original).unwrap();
        assert_eq!(check(&original[..11]).unwrap_err().code,ErrorCode::CandidateRejected);
        for (q,bad) in [
            (0,[1,2]),(0,[1,4]),(0,[2,2]),(0,[3,0]),(0,[4,0]),
            (1,[1,2]),(1,[1,3]),(1,[2,1]),(1,[2,3]),(1,[3,0]),
            (2,[1,3]),(2,[2,2]),(2,[3,1]),(3,[1,0]),(3,[0,1]),
            (4,[2,0]),(4,[3,0]),(5,[1,1]),(5,[1,3]),(5,[2,2]),(5,[3,0]),
        ] {
            let mut words = original;
            words[2*q..2*q+2].copy_from_slice(&bad);
            assert_eq!(check(&words).unwrap_err().code,ErrorCode::CandidateRejected);
        }
    }
    ledger.seal().unwrap();
}

#[test]
fn gap_report_observes_the_same_budget_until_all_three_results_are_handed_over() {
    let area = target();
    let index = super::super::published_region_connectivity(Input::Algebraic(&area),CANCEL,0).unwrap();
    let queries = [disk(0,0,1),disk(6,8,1),disk(0,5,0),disk(-20,6,2)];
    let state = CancellationState::new();
    let token = state.token();
    let query = Query::Gaps(u32::MAX);
    let budget = |limit| disks::budget_for(&index,&queries,token,0,limit,query).unwrap();
    let full = budget(WORKING_SET_LIMIT);
    let base = disks::budget_for(&index,&[],token,0,WORKING_SET_LIMIT,query).unwrap();
    let transfer = cosmos_runtime::three_shared_results_control_cost::<u32>().unwrap();
    assert_eq!(full.snapshot().exit,base.snapshot().exit+transfer);
    base.seal().unwrap();
    let (placed,words) = disks::execute_for(&index,&queries,token,&full,query,|| {}).unwrap();
    assert_eq!(placed.get(0),Some(DiskPlacement::StrictlyInside));
    assert_eq!(placed.get(1),Some(DiskPlacement::Disjoint));
    assert_eq!(&words.unwrap().as_slice()[..6],&[2,4,2,4,0,0]);
    let bytes = area.borrowed_bytes().unwrap()+index.index_bytes().unwrap()
        +(size_of_val(&queries)+token.borrowed_state_bytes()) as u64;
    assert_eq!(full.snapshot().borrowed,bytes);
    assert_eq!(full.snapshot().state,LedgerState::ClosedWithResult);
    let peak = full.snapshot().high_water;
    let low = budget(peak-1);
    let e = disks::execute_for(&index,&queries,token,&low,query,|| panic!("不得提交")).err().unwrap();
    assert_eq!(e.code,ErrorCode::BudgetExceeded);
    let stop = budget(peak);
    let e = disks::execute_for(&index,&queries,token,&stop,query,|| state.request_cancel()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water,peak);
    for s in [low.snapshot(),stop.snapshot()] {
        assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
    }
    std::println!("圆盘有界间距受控峰值 {peak} 字节");
}
