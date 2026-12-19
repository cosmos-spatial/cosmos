use super::{check,entry::{budget,execute},map::{self,Change},super::super::Arena};
use crate::{
    LineProjectionFrame as Frame, PublishedAlgebraicProjection as Image, project_published_algebraic_region,
    publish_round_union,region_boolean::WORKING_SET_LIMIT,segment_profile::{ClearanceSupport,RoundSupport},
};
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,ErrorStage,Result};
use cosmos_pointset::{Point,RawPoint32};
use cosmos_runtime::{LedgerState,ResourceLedger};

const NONE: CancellationToken<'static> = CancellationToken::empty();
const FROM: Frame<'static> = Frame::from_integers([0,0],[3,4]);
const TO: Frame<'static> = Frame::from_integers([3,4],[-6,-8]);

fn disk(x: i32) -> Result<Image> {
    let center = Point::try_from_i32(RawPoint32::new(x,0))?;
    let through = Point::try_from_i32(RawPoint32::new(x+2,2))?;
    let region = publish_round_union(&[RoundSupport {
        support: ClearanceSupport::Circle { center,through }, diameter_nm:8,
    }],NONE,0)?;
    Ok(project_published_algebraic_region(&region,FROM,NONE,0)?.0)
}

fn sealed(ledger: &ResourceLedger) {
    let s = ledger.snapshot();
    assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
}

#[test]
fn a_valid_reframed_interval_of_the_same_length_can_still_be_displaced() -> Result<()> {
    let a = disk(0)?;
    let b = disk(1)?;
    let moved = b.reframe(TO)?;
    let target = moved.frame()?.inputs();
    let ledger = budget(&b,TO,NONE,0,WORKING_SET_LIMIT)?;
    {
        let mut w = Arena::new(&ledger,NONE)?;
        let change = Change::new(&mut w,b.frame()?.inputs(),target,map::rational)?;
        let rows = map::collect(&mut w,&b,change)?;
        drop(w);
        let mut scratch = Arena::new(&ledger,NONE)?;
        check::verify(&mut scratch,&b,target,&rows,moved.0.as_slice())?;
        let e = check::verify(&mut scratch,&a,target,&rows,moved.0.as_slice()).unwrap_err();
        assert_eq!(e.code,ErrorCode::CandidateRejected);
    }
    ledger.seal()?;
    sealed(&ledger);
    Ok(())
}

#[test]
fn actual_frozen_target_or_formula_corruption_is_rejected() -> Result<()> {
    let a = disk(0)?;
    for fault in 0..3 {
        let ledger = budget(&a,TO,NONE,0,WORKING_SET_LIMIT)?;
        let e = execute(&a,TO,&ledger,NONE,|words| {
            assert_eq!(words[0],1);
            let data = 9;
            let first = data+words[5] as usize;
            match fault {
                0 => words[data+3] ^= 1,
                1 => words[first+1] = u32::MAX,
                _ => words[8] = 1,
            }
        },|| panic!("损坏换帧结果不得移交")).err().unwrap();
        assert_eq!(e.code,ErrorCode::CandidateRejected);
        sealed(&ledger);
    }
    Ok(())
}

#[test]
fn reframe_uses_one_budget_and_returns_it_on_rejection_or_final_cancel() -> Result<()> {
    let image = disk(0)?;
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(&image,TO,token,0,WORKING_SET_LIMIT)?;
    let (_,price) = execute(&image,TO,&full,token,|_| {},|| {})?;
    assert_eq!(full.snapshot().state,LedgerState::ClosedWithResult);
    let peak = price.peak_controlled_bytes;
    let low = budget(&image,TO,token,0,peak-1)?;
    let e = execute(&image,TO,&low,token,|_| {},|| panic!("预算不足不得提交")).err().unwrap();
    assert_eq!(e.code,ErrorCode::BudgetExceeded);
    sealed(&low);
    let exact = budget(&image,TO,token,0,peak)?;
    let e = execute(&image,TO,&exact,token,|_| {},|| state.request_cancel()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(exact.snapshot().high_water,peak);
    sealed(&exact);
    std::println!("代数投影反向换帧受控峰值 {peak} 字节");
    Ok(())
}
