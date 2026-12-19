use super::{audit,entry::{budget,closest,threshold},select,super::super::Arena};
use crate::{
    LineProjectionFrame, PublishedAlgebraicProjection as Image, project_published_algebraic_region,
    publish_round_union,region_boolean::WORKING_SET_LIMIT,segment_profile::{ClearanceSupport,RoundSupport},
};
use core::cmp::Ordering::{Equal,Greater,Less};
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,ErrorStage,Result};
use cosmos_pointset::{Point,RawPoint32};
use cosmos_runtime::{LedgerState,ResourceLedger};

const NONE: CancellationToken<'static> = CancellationToken::empty();

fn pads(xs: &[i32]) -> Result<Image> {
    let input = xs.iter().map(|&x| {
        let p = Point::try_from_i32(RawPoint32::new(x,0))?;
        Ok(RoundSupport { support:ClearanceSupport::Point(p),diameter_nm:2 })
    }).collect::<Result<Vec<_>>>()?;
    let region = publish_round_union(&input,NONE,0)?;
    let frame = LineProjectionFrame::from_integers([0,0],[1,0]);
    Ok(project_published_algebraic_region(&region,frame,NONE,0)?.0)
}

fn sealed(ledger: &ResourceLedger) {
    let s = ledger.snapshot();
    assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
}

#[test]
fn valid_later_equal_span_does_not_prove_the_earliest_minimum() -> Result<()> {
    let a = pads(&[0,8])?;
    let b = pads(&[4])?;
    let later = pads(&[8])?;
    let side = [&later,&b];
    let word_owner = later.closest_span(&b)?;
    let ledger = budget([&a,&b],NONE,0,WORKING_SET_LIMIT)?;
    {
        let mut w = Arena::new(&ledger,NONE)?;
        let pick = select::closest(&mut w,side)?;
        // [5,7] 是右侧的合法最短连接。两侧都有选择时应取 [1,3]。
        audit::closest(&mut w,side,pick,word_owner.0.as_slice())?;
        let e = audit::closest(&mut w,[&a,&b],pick,word_owner.0.as_slice()).unwrap_err();
        assert_eq!(e.code,ErrorCode::CandidateRejected);
    }
    ledger.seal()?;
    sealed(&ledger);
    Ok(())
}

#[test]
fn altered_order_or_frozen_connection_is_rejected_before_return() -> Result<()> {
    let a = pads(&[0,8])?;
    let b = pads(&[4])?;
    let empty = pads(&[])?;
    for (pair,value) in [
        ([&a,&b],Some(Greater)),([&a,&b],Some(Less)),([&a,&b],None),([&empty,&a],Some(Equal)),
    ] {
        let ledger = budget(pair,NONE,0,WORKING_SET_LIMIT)?;
        let e = threshold(pair,2,&ledger,NONE,|rank| *rank=value,|| panic!("错误次序不得交付")).unwrap_err();
        assert_eq!(e.code,ErrorCode::CandidateRejected);
        sealed(&ledger);
    }
    let pair = [&a,&b];
    let ledger = budget(pair,NONE,0,WORKING_SET_LIMIT)?;
    let e = closest(pair,&ledger,NONE,|words| *words.last_mut().unwrap() ^= 1,
        || panic!("损坏的连接段不得移交")).err().unwrap();
    assert_eq!(e.code,ErrorCode::CandidateRejected);
    sealed(&ledger);
    Ok(())
}

#[test]
fn both_paths_reject_one_byte_short_and_observe_commit_cancellation() -> Result<()> {
    let (a,b) = (pads(&[-13,13])?,pads(&[0])?);
    let pair = [&a,&b];
    for output in [false,true] {
        let state = CancellationState::new();
        let token = state.token();
        let call = |ledger:&ResourceLedger, stop:bool| {
            let last = || { if stop { state.request_cancel(); } };
            if output {
                closest(pair,ledger,token,|_| {},last).map(|(_,cost)|cost)
            } else {
                threshold(pair,u64::MAX,ledger,token,|_| {},last).map(|(_,cost)|cost)
            }
        };
        let full = budget(pair,token,0,WORKING_SET_LIMIT)?;
        let cost = call(&full,false)?;
        if output {
            assert_eq!(full.snapshot().state,LedgerState::ClosedWithResult);
        } else {
            sealed(&full);
        }
        let peak = cost.peak_controlled_bytes;
        let low = budget(pair,token,0,peak-1)?;
        assert_eq!(call(&low,false).unwrap_err().code,ErrorCode::BudgetExceeded);
        sealed(&low);
        let exact = budget(pair,token,0,peak)?;
        let e = call(&exact,true).unwrap_err();
        assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
        assert_eq!(exact.snapshot().high_water,peak);
        sealed(&exact);
        std::println!("代数投影交付连接段={output} 受控峰值 {peak} 字节");
    }
    Ok(())
}
