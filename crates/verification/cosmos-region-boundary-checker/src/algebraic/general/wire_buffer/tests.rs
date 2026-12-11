use super::*;
use crate::algebraic::general::generate::BlockKind;
use cosmos_foundation::ErrorCode;
use cosmos_intersection::ContourClosure;
use cosmos_runtime::LedgerState;
use cosmos_support_checker::{DirectedContour,DirectedFragment,publish_integer_support};

const CANCEL:CancellationToken<'static>=CancellationToken::empty();

fn wire()->PublishedSupport {
    let fragments=[DirectedFragment::Segment {start:[0,0],end:[8,0]}];
    publish_integer_support(&[DirectedContour {fragments:&fragments,closure:ContourClosure::Open}],CANCEL,0).unwrap()
}

fn budget(source:&PublishedSupport,limit:u64)->ResourceLedger {
    ResourceLedger::new(source.borrowed_bytes().unwrap()+size_of::<CancellationState>() as u64,
        fixed_control(0).unwrap(),limit,limit).unwrap()
}

#[test]
fn wrong_endpoint_disk_is_rejected_even_with_correct_radius_and_cycle() {
    let source=wire();
    let ledger=budget(&source,WORKING_SET_LIMIT);
    let mut g=Geometry::new(&ledger,CANCEL).unwrap();
    let diameter=g.integer(4).unwrap();
    let radius=radius(&mut g,4,diameter).unwrap();
    let mut draft=draft::stage(&mut g,&source,radius,&ledger).unwrap();
    verify::check(&mut g,&source,4,radius,&draft,&ledger).unwrap();
    let caps:Vec<_>=draft.blocks.blocks.as_slice().iter().filter(|b|matches!(b.kind,BlockKind::Cap(_)))
        .map(|b|b.range).collect();
    assert_eq!(caps.len(),2);
    let [a,b]=caps[0];
    let [c,d]=caps[1];
    assert_eq!(b-a,d-c);
    draft.blocks.pieces.as_mut_slice().copy_within(c..d,a);
    assert_eq!(verify::check(&mut g,&source,4,radius,&draft,&ledger).unwrap_err().code,ErrorCode::CandidateRejected);
}

#[test]
fn wire_buffer_releases_pending_result_on_budget_or_final_cancel() {
    let source=wire();
    let ledger=budget(&source,WORKING_SET_LIMIT);
    assert_eq!(execute(&source,3,CANCEL,&ledger,||{}).unwrap().piece_count(),4);
    let high=ledger.snapshot().high_water;
    let limited=budget(&source,high-1);
    let error=execute(&source,3,CANCEL,&limited,||panic!("预算失败不进入提交")).err().unwrap();
    assert_eq!(error.code,ErrorCode::BudgetExceeded);
    let state=CancellationState::new();
    let cancelled=budget(&source,high);
    let error=execute(&source,3,state.token(),&cancelled,||state.request_cancel()).err().unwrap();
    assert_eq!((error.code,error.stage,error.input_index),(ErrorCode::Cancelled,Some(ErrorStage::Commit),None));
    for end in [limited.snapshot(),cancelled.snapshot()] {
        assert_eq!((end.state,end.used,end.pending),(LedgerState::Sealed,end.exit,0));
    }
    std::println!("开线奇数直径缓冲受控峰值 {high} 字节");
}

#[test]
fn empty_wire_buffer_checks_outer_cost_on_both_shortcuts() {
    let populated=wire();
    let empty=publish_integer_support(&[],CANCEL,0).unwrap();
    for (source,diameter) in [(&populated,0),(&empty,4)] {
        let exact=WORKING_SET_LIMIT-empty_borrowed()-empty_control(0).unwrap();
        assert_eq!(buffer_published_wire(source,diameter,CANCEL,exact).unwrap().piece_count(),0);
        for outer in [exact+1,WORKING_SET_LIMIT] {
            let error=buffer_published_wire(source,diameter,CANCEL,outer).err().unwrap();
            assert_eq!(error.code,ErrorCode::BudgetExceeded);
        }
    }
    let fixed=empty_control(0).unwrap();
    let total=empty_borrowed()+fixed;
    let ledger=ResourceLedger::new(empty_borrowed(),fixed,total,total).unwrap();
    let state=CancellationState::new();
    let error=execute_empty(state.token(),&ledger,||state.request_cancel()).err().unwrap();
    assert_eq!((error.code,error.stage,error.input_index),(ErrorCode::Cancelled,Some(ErrorStage::Commit),None));
    let end=ledger.snapshot();
    assert_eq!((end.state,end.used,end.pending,end.high_water),(LedgerState::Sealed,fixed,0,total));
}
