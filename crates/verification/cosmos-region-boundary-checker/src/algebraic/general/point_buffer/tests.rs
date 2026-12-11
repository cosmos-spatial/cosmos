use super::*;
use cosmos_foundation::ErrorCode;
use cosmos_pointset::create_point_set_i32;
use cosmos_pointset_checker::RawPoint32;
use cosmos_runtime::LedgerState;

const CANCEL:CancellationToken<'static>=CancellationToken::empty();

fn points()->PointSet {
    create_point_set_i32(&[RawPoint32::new(0,0),RawPoint32::new(3,4),RawPoint32::new(6,8)]).unwrap()
}

fn budget(source:&PointSet,limit:u64)->ResourceLedger {
    ResourceLedger::new(source.borrowed_bytes().unwrap()+size_of::<CancellationState>() as u64,
        fixed_control(0).unwrap(),limit,limit).unwrap()
}

#[test]
fn checked_collinear_branch_rejects_swapped_roots() {
    let source=points();
    let ledger=budget(&source,WORKING_SET_LIMIT);
    for (diameter,has_root) in [(10,true),(13,false)] {
        let mut draft=draft::stage(&source,3,diameter,&ledger,CANCEL).unwrap();
        assert!(draft.collinear && draft.edges.len()==4);
        verify::check(&source,3,diameter,&draft,&ledger,CANCEL).unwrap();
        let cut=draft.cuts.as_mut_slice()[0].as_mut().unwrap();
        assert!(cut.iter().flatten().all(|v|v.root.is_some()==has_root));
        cut.swap(0,1);
        assert_eq!(verify::check(&source,3,diameter,&draft,&ledger,CANCEL).unwrap_err().code,ErrorCode::CandidateRejected);
    }
}

#[test]
fn square_reduction_reaches_both_u128_limbs_without_rounding() {
    use number::{Axis,Ratio};
    let max=u128::from(u64::MAX);
    let perfect=max*max;
    assert_eq!(Ratio::positive(u128::MAX,1).unwrap().exact_root(),None);
    assert_eq!(Ratio::positive(1,perfect).unwrap().exact_root(),Some([1,max]));
    assert_eq!(Ratio::positive(64,100).unwrap().exact_root(),Some([4,5]));
    let [a,b]=Axis::cut_pair(0,false,Ratio::positive(perfect,1).unwrap()).unwrap();
    assert!(a.root.is_none() && b.root.is_none());
    assert_eq!(a.center.parts(),(true,max,1));
    assert_eq!(b.center.parts(),(false,max,1));
}

#[test]
fn point_buffer_releases_pending_result_on_budget_or_final_cancel() {
    let source=points();
    let ledger=budget(&source,WORKING_SET_LIMIT);
    assert_eq!(execute(&source,10,CANCEL,&ledger,||{}).unwrap().edge_count(),4);
    let high=ledger.snapshot().high_water;
    let limited=budget(&source,high-1);
    let error=execute(&source,10,CANCEL,&limited,||panic!("预算失败不进入提交")).err().unwrap();
    assert_eq!(error.code,ErrorCode::BudgetExceeded);
    let state=CancellationState::new();
    let cancelled=budget(&source,high);
    let error=execute(&source,10,state.token(),&cancelled,||state.request_cancel()).err().unwrap();
    assert_eq!((error.code,error.stage,error.input_index),(ErrorCode::Cancelled,Some(ErrorStage::Commit),None));
    for end in [limited.snapshot(),cancelled.snapshot()] {
        assert_eq!((end.state,end.used,end.pending),(LedgerState::Sealed,end.exit,0));
    }
    std::println!("点缓冲三盘共线用例受控峰值 {high} 字节");
}

#[test]
fn empty_point_buffer_accounts_for_its_actual_frozen_exterior() {
    let fixed=empty_control(0).unwrap();
    let create=|limit|ResourceLedger::new(empty_borrowed(),fixed,limit,limit).unwrap();
    let ledger=create(WORKING_SET_LIMIT);
    let area=execute_empty(CANCEL,&ledger,||{}).unwrap();
    assert_eq!((area.point_count(),area.edge_count(),area.walk_count(),area.component_count()),(0,0,0,1));
    assert!(matches!(area.component(0).unwrap().kind,cosmos_region_boundary::RegionComponentKind::Exterior));
    let complete=ledger.snapshot();
    assert_eq!(complete.state,LedgerState::ClosedWithResult);
    assert!(complete.high_water>complete.borrowed+complete.exit);
    let source=points();
    assert!(source.borrowed_bytes().unwrap()>size_of::<PointSet>() as u64);
    for (source,diameter) in [(&source,0),(&PointSet::default(),10)] {
        let exact=WORKING_SET_LIMIT-complete.high_water;
        assert_eq!(buffer_published_points(source,diameter,CANCEL,exact).unwrap().component_count(),1);
        let error=buffer_published_points(source,diameter,CANCEL,exact+1).err().unwrap();
        assert_eq!(error.code,ErrorCode::BudgetExceeded);
    }
    let state=CancellationState::new();
    let ledger=create(complete.high_water);
    let error=execute_empty(state.token(),&ledger,||state.request_cancel()).err().unwrap();
    assert_eq!((error.code,error.stage,error.input_index),(ErrorCode::Cancelled,Some(ErrorStage::Commit),None));
    let end=ledger.snapshot();
    assert_eq!((end.state,end.used,end.pending),(LedgerState::Sealed,end.exit,0));
    assert_eq!(end.high_water,complete.high_water);
}

#[test]
fn singleton_disk_exact_budget_and_final_cancellation() {
    let source = create_point_set_i32(&[RawPoint32::new(17, -8)]).unwrap();
    let borrowed = source.borrowed_bytes().unwrap() + size_of::<CancellationState>() as u64;
    let fixed = singleton_control(0).unwrap();
    let create = |limit| ResourceLedger::new(borrowed, fixed, limit, limit).unwrap();
    let ledger = create(WORKING_SET_LIMIT);
    let full = execute(&source, 17, CANCEL, &ledger, || {}).unwrap();
    let high = ledger.snapshot().high_water;
    assert_eq!(full.edge_count(), 2);
    let limited = create(high - 1);
    let error = execute(&source, 17, CANCEL, &limited, || panic!("预算失败不得提交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    let state = CancellationState::new();
    let cancelled = create(high);
    let error = execute(&source, 17, state.token(), &cancelled, || state.request_cancel()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    for end in [limited.snapshot(), cancelled.snapshot()] {
        assert_eq!((end.state, end.used, end.pending), (LedgerState::Sealed, end.exit, 0));
    }
    let exact = WORKING_SET_LIMIT - high;
    assert_eq!(buffer_published_points(&source, 17, CANCEL, exact).unwrap().edge_count(), 2);
    assert_eq!(buffer_published_points(&source, 17, CANCEL, exact + 1).err().unwrap().code, ErrorCode::BudgetExceeded);
    let error = buffer_published_points(&source, 17, state.token(), 0).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    assert_eq!(source.get(0).unwrap().x(), 17);
    std::println!("单圆盘冻结峰值 {high} B（输入 {borrowed} B，固定控制 {fixed} B）");
}

#[test]
fn singleton_disk_agrees_with_preexisting_arrangement_numbering() {
    let source = create_point_set_i32(&[RawPoint32::new(-17, 8)]).unwrap();
    let ledger = budget(&source, WORKING_SET_LIMIT);
    let old = {
        let draft = draft::stage(&source, 1, 7, &ledger, CANCEL).unwrap();
        verify::check(&source, 1, 7, &draft, &ledger, CANCEL).unwrap();
        publish::prepare(&draft, &ledger, CANCEL).unwrap()
    }.finish(CANCEL).unwrap();
    let new = buffer_published_points(&source, 7, CANCEL, 0).unwrap();
    let read = |value| publication::disk::identify(value, CANCEL).unwrap().unwrap().terms();
    assert_eq!(read(&old), read(&new));
    assert_eq!(read(&new), (-17, 8, 7));
}
