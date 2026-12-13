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
fn center_order_disk_limit_and_every_wrong_class_are_rejected() {
    let (area,empty) = (target(),PublishedAlgebraicRegion::empty());
    let inputs = [Input::Algebraic(&area),Input::Algebraic(&empty)];
    let index = super::super::published_region_connectivity(inputs[0],CANCEL,0).unwrap();
    let qs = [
        disk(0,0,0),disk(0,0,9),disk(0,0,10),disk(3,4,1),disk(6,8,10),disk(6,8,9),
    ];
    let ledger = disks::budget(&index,&qs,CANCEL,0,WORKING_SET_LIMIT).unwrap();
    {
        let mut g = Geometry::new(&ledger,CANCEL).unwrap();
        let (f,split) = source::stage(&mut g,inputs,&ledger).unwrap();
        source::verify(&mut g,&f,split,inputs).unwrap();
        axes::check_support(&mut g,&f).unwrap();
        let mut points = qs.map(|d| d.center);
        disk_check::bind(&points,&qs,CANCEL).unwrap();
        points.swap(2,3);
        assert_eq!(disk_check::bind(&points,&qs,CANCEL).unwrap_err().code,ErrorCode::CandidateRejected);
        points.swap(2,3);
        let words = prepare_centers(&mut g,&f,&index,&points,&ledger).unwrap();
        let table = Table::read(qs.len(),words.as_slice()).unwrap();
        let grid = Grid::disks(&mut g,&f,&qs,&ledger).unwrap();
        grid.check_disks(&mut g,&f,&qs).unwrap();
        let mut altered = qs;
        altered[4].diameter_nm += 1;
        assert_eq!(grid.check_disks(&mut g,&f,&altered).unwrap_err().code,ErrorCode::CandidateRejected);
        let check = |rows:&[u32]| disk_check::check(&g,&f,&grid,&qs,table,rows,&ledger,None);
        let original = [0,1,2,3,4,5];
        check(&original).unwrap();
        assert_eq!(check(&original[..5]).unwrap_err().code,ErrorCode::CandidateRejected);
        for (i,&old) in original.iter().enumerate() {
            let mut rows = original;
            for bad in [0,1,2,3,4,5,u32::MAX] {
                if old==bad { continue; }
                rows[i] = bad;
                assert_eq!(check(&rows).unwrap_err().code,ErrorCode::CandidateRejected);
            }
        }
    }
    ledger.seal().unwrap();
}

#[test]
fn both_frozen_outputs_share_the_ledger_and_recover_on_late_failure() {
    let area = target();
    let index = super::super::published_region_connectivity(Input::Algebraic(&area),CANCEL,0).unwrap();
    let queries = [disk(5,0,0),disk(1,1,6),disk(3,4,1),disk(6,8,10),disk(6,8,11)];
    let state = CancellationState::new();
    let token = state.token();
    let budget = |limit| disks::budget(&index,&queries,token,0,limit).unwrap();
    let full = budget(WORKING_SET_LIMIT);
    let hits = disks::execute(&index,&queries,token,&full,|| {}).unwrap();
    assert_eq!(hits.get(3),Some(DiskPlacement::Touches));
    assert_eq!(hits.get(4),Some(DiskPlacement::Straddles));
    let bytes = area.borrowed_bytes().unwrap()+index.index_bytes().unwrap()
        +(size_of_val(&queries)+token.borrowed_state_bytes()) as u64;
    assert_eq!(full.snapshot().borrowed,bytes);
    assert_eq!(full.snapshot().state,LedgerState::ClosedWithResult);
    let peak = full.snapshot().high_water;
    let low = budget(peak-1);
    let e = disks::execute(&index,&queries,token,&low,|| panic!("预算不足不可提交")).err().unwrap();
    assert_eq!(e.code,ErrorCode::BudgetExceeded);
    let stop = budget(peak);
    let e = disks::execute(&index,&queries,token,&stop,|| state.request_cancel()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water,peak);
    for s in [low.snapshot(),stop.snapshot()] {
        assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
    }
    std::println!("整盘包覆受控峰值 {peak} 字节");
}
