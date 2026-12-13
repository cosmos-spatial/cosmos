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
fn a_contact_and_an_intrusion_on_one_original_require_a_single_intrusion() {
    let (area,empty) = (target(),PublishedAlgebraicRegion::empty());
    let inputs = [Input::Algebraic(&area),Input::Algebraic(&empty)];
    let index = super::super::published_region_connectivity(inputs[0],CANCEL,0).unwrap();
    let qs = [disk(0,0,10),disk(3,5,6),disk(-3,5,6),disk(0,0,0)];
    let ledger = disks::budget_for(&index,&qs,CANCEL,0,WORKING_SET_LIMIT,Query::Trace).unwrap();
    {
        let mut g = Geometry::new(&ledger,CANCEL).unwrap();
        let (f,split) = source::stage(&mut g,inputs,&ledger).unwrap();
        source::verify(&mut g,&f,split,inputs).unwrap();
        axes::check_support(&mut g,&f).unwrap();
        let points = qs.map(|d| d.center);
        let words = prepare_centers(&mut g,&f,&index,&points,&ledger).unwrap();
        let table = Table::read(qs.len(),words.as_slice()).unwrap();
        // 独立读取北极所在规范原边。两盘在北极点恰触及一侧，在另一侧进入。
        let north = prepare_centers(&mut g,&f,&index,&[disk(0,5,0).center],&ledger).unwrap();
        let Some(Location::Boundary { pieces,.. }) = Table::read(1,north.as_slice()).unwrap().get(0)
            else { panic!("应在圆弧北极") };
        assert_eq!(pieces.len(),1);
        let grid = Grid::disks(&mut g,&f,&qs,&ledger).unwrap();
        grid.check_disks(&mut g,&f,&qs).unwrap();
        let check = |rows:&[u32]| -> Result<()> {
            let audit = disk_audit::Audit::new(&index,qs.len(),rows,&ledger,CANCEL)?;
            disk_check::check(&g,&f,&grid,&qs,table,&[2,3,3,0],&ledger,Some(audit))
        };
        let top = pieces[0];
        let original = [0,2,3,4,4,0,0,1,0,top,1,top,1];
        check(&original).unwrap();
        for (i,bad) in [(0,1),(1,3),(2,1),(3,3),(4,5),(5,1),(6,1),(7,0),(8,2),(9,1-top),(10,0),(11,2),(12,0)] {
            let mut altered = original;
            altered[i] = bad;
            assert_eq!(check(&altered).unwrap_err().code,ErrorCode::CandidateRejected);
        }
        for altered in [
            &[0,2,3,4,4,1,0,0,0,top,1,top,1][..],
            &[0,1,2,3,3,0,0,top,1,top,1],
            &[0,2,3,4,5,0,0,1,0,top,1,top,1,top,0],
            &original[..12],
        ] {
            assert_eq!(check(altered).unwrap_err().code,ErrorCode::CandidateRejected);
        }
    }
    ledger.seal().unwrap();
    let out = index.trace_disks(&qs,CANCEL,0).unwrap();
    for q in [1,2] {
        assert_eq!(out.hit_count(q),Some(1));
        assert!(out.hit(q,0).unwrap().enters_interior);
    }
}

#[test]
fn transfer_control_is_planned_per_return_and_failure_unwinds_all_three_results() {
    let area = target();
    let index = super::super::published_region_connectivity(Input::Algebraic(&area),CANCEL,0).unwrap();
    let queries = [disk(5,0,0),disk(1,1,6),disk(3,4,1),disk(6,8,10),disk(6,8,11)];
    let state = CancellationState::new();
    let token = state.token();
    for (traced,control) in [
        (false,cosmos_runtime::two_shared_results_control_cost::<u32>().unwrap()),
        (true,cosmos_runtime::three_shared_results_control_cost::<u32>().unwrap()),
    ] {
        let empty = disks::budget_for(&index,&[],token,0,WORKING_SET_LIMIT,if traced { Query::Trace } else { Query::Placement }).unwrap();
        let full = disks::budget_for(&index,&queries,token,0,WORKING_SET_LIMIT,if traced { Query::Trace } else { Query::Placement }).unwrap();
        assert_eq!(full.snapshot().exit,empty.snapshot().exit+control);
        std::println!("盘查询附加移交控制 traced={traced} {control} 字节");
        empty.seal().unwrap();
        full.seal().unwrap();
    }
    let budget = |limit| disks::budget_for(&index,&queries,token,0,limit,Query::Trace).unwrap();
    let full = budget(WORKING_SET_LIMIT);
    let out = disks::execute_for(&index,&queries,token,&full,Query::Trace,|| {}).unwrap();
    assert_eq!(out.0.get(3),Some(DiskPlacement::Touches));
    assert_eq!(out.0.get(4),Some(DiskPlacement::Straddles));
    let bytes = area.borrowed_bytes().unwrap()+index.index_bytes().unwrap()
        +(size_of_val(&queries)+token.borrowed_state_bytes()) as u64;
    assert_eq!(full.snapshot().borrowed,bytes);
    assert_eq!(full.snapshot().state,LedgerState::ClosedWithResult);
    let peak = full.snapshot().high_water;
    let low = budget(peak-1);
    let e = disks::execute_for(&index,&queries,token,&low,Query::Trace,|| panic!("预算不足不可提交")).err().unwrap();
    assert_eq!(e.code,ErrorCode::BudgetExceeded);
    let stop = budget(peak);
    let e = disks::execute_for(&index,&queries,token,&stop,Query::Trace,|| state.request_cancel()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water,peak);
    for s in [low.snapshot(),stop.snapshot()] {
        assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
    }
    std::println!("逐盘边界追溯受控峰值 {peak} 字节");
}
