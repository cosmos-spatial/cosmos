use super::*;
use super::super::tests::nested;
use cosmos_foundation::CancellationState;
use cosmos_runtime::LedgerState;

const CANCEL: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn an_independently_valid_region_cannot_certify_the_wrong_request() {
    let (r,empty) = (nested(),PublishedAlgebraicRegion::empty());
    let inputs = [Input::Algebraic(&r),Input::Algebraic(&empty)];
    let c = super::super::published_region_connectivity(inputs[0],CANCEL,0).unwrap();
    let ledger = budget(&c,Pick::Holes(&[1,2]),CANCEL,0,WORKING_SET_LIMIT).unwrap();
    {
        let mut g = Geometry::new(&ledger,CANCEL).unwrap();
        let (f,split) = source::stage(&mut g,inputs,&ledger).unwrap();
        with_overlay(&mut g,&f,split,inputs,MaterialBooleanOperation::Union,&ledger,|g,f,a,old,ledger| {
            for (actual,bad) in [
                (Pick::Holes(&[1]),Pick::Holes(&[2])),
                (Pick::Holes(&[2]),Pick::FillHoles(&[2])),
                (Pick::Holes(&[1,2]),Pick::Holes(&[1])),
                (Pick::Interiors(&[0]),Pick::Interiors(&[0,1])),
                (Pick::Closed(&[2]),Pick::Closed(&[1])),
                (Pick::FillHoles(&[1]),Pick::FillAllHoles),
                (Pick::FillAllHoles,Pick::FillHoles(&[2])),
            ] {
                let new = decide::coverage(g,f,a,&c,actual,ledger)?;
                verify::bound(a,f,old,&new,&c,actual,ledger,CANCEL)?;
                let e = verify::bound(a,f,old,&new,&c,bad,ledger,CANCEL).unwrap_err();
                assert_eq!(e.code,ErrorCode::CandidateRejected);
            }
            Ok(())
        }).unwrap();
    }
    ledger.seal().unwrap();
}

#[test]
fn selection_borrows_query_and_ids_and_returns_only_the_area() {
    let r = nested();
    let c = super::super::published_region_connectivity(Input::Algebraic(&r),CANCEL,0).unwrap();
    let state = CancellationState::new();
    let token = state.token();
    let ids = [1usize,1];
    let pick = Pick::FillHoles(&ids);
    let full = budget(&c,pick,token,0,WORKING_SET_LIMIT).unwrap();
    let area = execute(&c,pick,token,&full,|| {}).unwrap();
    assert!(area.piece_count()>0);
    let bytes = r.borrowed_bytes().unwrap()+c.words.as_ref().unwrap().allocation_bytes()
        +(size_of_val(&c)+size_of_val(&ids)+token.borrowed_state_bytes()) as u64;
    assert_eq!(full.snapshot().borrowed,bytes);
    assert_eq!(full.snapshot().state,LedgerState::ClosedWithResult);
    let peak = full.snapshot().high_water;
    let low = budget(&c,pick,token,0,peak-1).unwrap();
    let e = execute(&c,pick,token,&low,|| panic!("预算不足时不得提交")).err().unwrap();
    assert_eq!(e.code,ErrorCode::BudgetExceeded);
    let stop = budget(&c,pick,token,0,peak).unwrap();
    let e = execute(&c,pick,token,&stop,|| state.request_cancel()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water,peak);
    let none = Pick::Holes(&[]);
    let empty = budget(&c,none,CANCEL,0,WORKING_SET_LIMIT).unwrap();
    assert_eq!(execute(&c,none,CANCEL,&empty,|| {}).unwrap().piece_count(),0);
    for s in [low.snapshot(),stop.snapshot(),empty.snapshot()] {
        assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
    }
    assert!(c.select(Pick::FillAllHoles,CANCEL,0).unwrap().piece_count()>0);
    std::println!("按号填孔受控峰值 {peak} 字节");
}
