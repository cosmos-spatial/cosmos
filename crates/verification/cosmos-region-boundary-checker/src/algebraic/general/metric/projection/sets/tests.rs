use super::{check,entry::{budget,execute},merge,super::super::Arena};
use crate::{
    LineProjectionFrame, PublishedAlgebraicProjection as Image, project_published_algebraic_region,
    publication::line_projection::ProjectionSetOperation as Op,publish_round_union,
    region_boolean::WORKING_SET_LIMIT,segment_profile::{ClearanceSupport,RoundSupport},
};
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,ErrorStage,Result};
use cosmos_pointset::{Point,RawPoint32};
use cosmos_runtime::{LedgerState,ResourceLedger};

const NONE: CancellationToken<'static> = CancellationToken::empty();

fn pad(x: i32, diameter_nm: u32) -> Result<Image> {
    let p = Point::try_from_i32(RawPoint32::new(x,0))?;
    let r = publish_round_union(&[RoundSupport {
        support: ClearanceSupport::Point(p),diameter_nm,
    }],NONE,0)?;
    let frame = LineProjectionFrame::from_integers([0,0],[1,0]);
    Ok(project_published_algebraic_region(&r,frame,NONE,0)?.0)
}

fn closed(ledger: &ResourceLedger) {
    let s = ledger.snapshot();
    assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
}

#[test]
fn verified_but_wrong_sets_cannot_hide_point_loss_a_filled_gap_or_excess() -> Result<()> {
    let (a,b,c) = (pad(0,2)?,pad(2,2)?,pad(4,2)?);
    let bridge = pad(2,6)?;
    let empty = a.intersect(&c)?;
    for (pair,op,wrong) in [
        ([&a,&b],Op::Intersection,&empty),
        ([&a,&c],Op::Union,&bridge),
        ([&a,&b],Op::Intersection,&a),
    ] {
        let ledger = budget(pair,NONE,0,WORKING_SET_LIMIT)?;
        {
            let mut w = Arena::new(&ledger,NONE)?;
            // 使用另一份同帧、合法、与其自身记录逐字匹配的目录。只能由真实集合核验排除。
            let rows = merge::collect([wrong,wrong],Op::Union,&mut w)?;
            check::verify(&mut w,[wrong,wrong],Op::Union,rows.as_slice(),wrong.0.as_slice())?;
            let err = check::verify(&mut w,pair,op,rows.as_slice(),wrong.0.as_slice()).unwrap_err();
            assert_eq!(err.code,ErrorCode::CandidateRejected);
        }
        ledger.seal()?;
        closed(&ledger);
    }
    Ok(())
}

#[test]
fn frozen_endpoint_rebinding_or_point_flag_does_not_publish() -> Result<()> {
    let (a,b) = (pad(0,2)?,pad(2,2)?);
    for fault in 0..3 {
        let pair = [&a,&b];
        let ledger = budget(pair,NONE,0,WORKING_SET_LIMIT)?;
        let err = execute(pair,Op::Intersection,&ledger,NONE,|words| {
            assert_eq!(words[0],1);
            let data = 9;
            let start = data + words[5] as usize;
            match fault {
                0 => words[start+1] = u32::MAX,
                1 => words[8] = 0,
                _ => words[data+3] = 0,
            }
        },|| panic!("损坏闭交不得移交")).err().unwrap();
        assert_eq!(err.code,ErrorCode::CandidateRejected);
        closed(&ledger);
    }
    Ok(())
}

#[test]
fn identical_owner_is_charged_once_and_never_committed_after_cancellation() -> Result<()> {
    let image = pad(3,7)?;
    let pair = [&image,&image];
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(pair,token,0,WORKING_SET_LIMIT)?;
    let (_,cost) = execute(pair,Op::Union,&full,token,|_| {},|| {})?;
    assert_eq!(full.snapshot().state,LedgerState::ClosedWithResult);
    assert_eq!(cost.borrowed_bytes,image.allocation_bytes()+core::mem::size_of_val(&image) as u64
        +token.borrowed_state_bytes() as u64);
    let peak = cost.peak_controlled_bytes;
    let low = budget(pair,token,0,peak-1)?;
    let e = execute(pair,Op::Union,&low,token,|_| {},|| panic!("少一字节不得提交")).err().unwrap();
    assert_eq!(e.code,ErrorCode::BudgetExceeded);
    closed(&low);
    let exact = budget(pair,token,0,peak)?;
    let e = execute(pair,Op::Union,&exact,token,|_| {},|| state.request_cancel()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(exact.snapshot().high_water,peak);
    closed(&exact);
    std::println!("同一投影的自并受控峰值 {peak} 字节");
    Ok(())
}
