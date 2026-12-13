use super::*;
use crate::{publish_round_union, segment_profile::{ClearanceSupport,RoundSupport}};
use cosmos_foundation::{CancellationState,ErrorCode};
use cosmos_pointset_checker::{Point,RawPoint32};
use cosmos_runtime::LedgerState;

const CANCEL: CancellationToken<'static> = CancellationToken::empty();

pub(super) fn nested() -> PublishedAlgebraicRegion {
    let p = |x| Point::try_from_i32(RawPoint32::new(x,0)).unwrap();
    let ring = |x| RoundSupport {
        support: ClearanceSupport::Circle { center:p(0),through:p(x) },diameter_nm:4,
    };
    let center = RoundSupport { support:ClearanceSupport::Point(p(0)),diameter_nm:2 };
    publish_round_union(&[ring(12),ring(6),center],CANCEL,0).unwrap()
}

#[test]
fn assigning_an_island_to_the_other_hole_is_rejected_even_with_the_right_totals() {
    let (r,empty) = (nested(),PublishedAlgebraicRegion::empty());
    let inputs = [Input::Algebraic(&r),Input::Algebraic(&empty)];
    let ledger = budget(inputs[0],CANCEL,0,WORKING_SET_LIMIT).unwrap();
    {
        let mut g = Geometry::new(&ledger,CANCEL).unwrap();
        let (f,split) = source::stage(&mut g,inputs,&ledger).unwrap();
        with_overlay(&mut g,&f,split,inputs,MaterialBooleanOperation::Union,&ledger,
            regions::tests::tamper).unwrap();
    }
    ledger.seal().unwrap();
}

#[test]
fn borrowed_input_peak_one_byte_short_and_last_cancellation() {
    let r = nested();
    let input = Input::Algebraic(&r);
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(input,token,0,WORKING_SET_LIMIT).unwrap();
    let c = execute(input,token,&full,|| {}).unwrap();
    assert_eq!(c.counts,[3,2,3]);
    assert_eq!(full.snapshot().borrowed,r.borrowed_bytes().unwrap()+token.borrowed_state_bytes() as u64);
    assert_eq!(full.snapshot().state,LedgerState::ClosedWithResult);
    let peak = full.snapshot().high_water;
    let low = budget(input,token,0,peak-1).unwrap();
    let e = execute(input,token,&low,|| panic!("少一字节不得提交")).err().unwrap();
    assert_eq!(e.code,ErrorCode::BudgetExceeded);
    let stop = budget(input,token,0,peak).unwrap();
    let e = execute(input,token,&stop,|| state.request_cancel()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water,peak);
    let empty = PublishedAlgebraicRegion::empty();
    let input = Input::Algebraic(&empty);
    let none = budget(input,CANCEL,0,WORKING_SET_LIMIT).unwrap();
    assert!(execute(input,CANCEL,&none,|| {}).unwrap().words.is_none());
    for s in [low.snapshot(),stop.snapshot(),none.snapshot()] {
        assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
    }
    std::println!("五层嵌套材料的分量查询受控峰值 {peak} 字节");
}
