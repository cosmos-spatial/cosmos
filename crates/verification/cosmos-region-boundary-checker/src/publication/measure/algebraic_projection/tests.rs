use super::{occupied_length, super::{entry::{budget,execute},evaluate::evaluate,result,source::Source}};
use crate::{
    LineProjectionFrame,PublishedAlgebraicProjection,project_published_algebraic_region,publish_round_union,
    region_boolean::WORKING_SET_LIMIT, segment_profile::{ClearanceSupport,RoundSupport},
};
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,ErrorStage,Result};
use cosmos_numeric::{IntegerSign,dyadic::DyadicContext};
use cosmos_pointset::{Point,RawPoint32};
use cosmos_runtime::{LedgerState,ResourceLedger};

const NONE: CancellationToken<'static> = CancellationToken::empty();

fn sample() -> Result<PublishedAlgebraicProjection> {
    let center = Point::try_from_i32(RawPoint32::new(3,-2))?;
    let through = Point::try_from_i32(RawPoint32::new(5,0))?;
    let r = publish_round_union(&[RoundSupport {
        support: ClearanceSupport::Circle { center,through }, diameter_nm:8,
    }],NONE,0)?;
    let frame = LineProjectionFrame::from_integers([1,-2],[1,3]);
    Ok(project_published_algebraic_region(&r,frame,NONE,0)?.0)
}

fn closed(ledger: &ResourceLedger) {
    let s = ledger.snapshot();
    assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
}

#[test]
fn two_resolved_denominators_can_have_an_unresolved_product() -> Result<()> {
    let image = sample()?;
    let ledger = budget(Source::AlgebraicProjection(&image),0,NONE,WORKING_SET_LIMIT)?;
    for bits in [64,96] {
        let ctx = DyadicContext::new(bits,&ledger,NONE);
        let d = ctx.ratio(IntegerSign::Positive,&[1],&[0,256])?;
        assert!(matches!(d.lower().0,IntegerSign::Positive));
        // 真实区间 [0,1]，两分母皆为 2^-40，只有下舍后的乘积可能为零。
        let span = occupied_length(&ctx,1,NONE,|i| {
            assert_eq!(i,0);
            Ok(([false,true],false))
        },|right| {
            let p = if right { ctx.copy(&d)? } else { ctx.zero() };
            Ok([p,ctx.copy(&d)?])
        },|| Ok([ctx.ratio(IntegerSign::Positive,&[1],&[1])?,ctx.zero()]))?;
        if bits == 64 {
            assert!(span.is_none());
            // 第一端的分母下界未分离，也不能把第二端上界为零的矛盾当作细化信号。
            let invalid = occupied_length(&ctx,1,NONE,|_| Ok(([false,true],false)),|right| {
                let q = if right { ctx.zero() } else { ctx.ratio(IntegerSign::Positive,&[1],&[0,0,2])? };
                Ok([ctx.zero(),q])
            },|| panic!("矛盾分母不能继续计长"));
            assert_eq!(invalid.err().unwrap().code,ErrorCode::CandidateRejected);
        } else {
            let x = span.unwrap();
            assert_eq!(x.lower().1,&[0,0,0,1]);
            assert_eq!(x.upper().1,x.lower().1);
        }
    }
    ledger.seal()?;
    closed(&ledger);
    Ok(())
}

#[test]
fn matching_values_do_not_authorize_rebinding_or_changing_a_frozen_bound() -> Result<()> {
    let a = sample()?;
    let b = sample()?;
    let source = Source::AlgebraicProjection(&a);
    let ledger = budget(source,0,NONE,WORKING_SET_LIMIT)?;
    {
        let ctx = DyadicContext::new(144,&ledger,NONE);
        let cert = evaluate(source,32,&ctx,&ledger,true,NONE)?.unwrap();
        assert!(cert.satisfies(&ctx)? && cert.area.is_none());
        let mut words = vec![0;result::encode(&cert,None,NONE)?];
        result::encode(&cert,Some(&mut words),NONE)?;
        result::check(&words,source,32,&cert,&ctx,NONE)?;
        let e = result::check(&words,Source::AlgebraicProjection(&b),32,&cert,&ctx,NONE).unwrap_err();
        assert_eq!(e.code,ErrorCode::CandidateRejected);
    }
    ledger.seal()?;
    closed(&ledger);
    let altered = budget(source,0,NONE,WORKING_SET_LIMIT)?;
    let e = execute(source,32,&altered,NONE,true,|words| *words.last_mut().unwrap() ^= 1,
        || panic!("冻结界遭改写不得提交")).err().unwrap();
    assert_eq!(e.code,ErrorCode::CandidateRejected);
    closed(&altered);
    Ok(())
}

#[test]
fn wide_root_table_and_frozen_result_share_one_budget_through_commit() -> Result<()> {
    let image = sample()?;
    let source = Source::AlgebraicProjection(&image);
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(source,0,token,WORKING_SET_LIMIT)?;
    let (_,cost) = execute(source,448,&full,token,true,|_| {},|| {})?;
    assert_eq!(full.snapshot().state,LedgerState::ClosedWithResult);
    let peak = cost.peak_controlled_bytes;
    let low = budget(source,0,token,peak-1)?;
    let e = execute(source,448,&low,token,true,|_| {},|| panic!("预算不足不得提交")).err().unwrap();
    assert_eq!(e.code,ErrorCode::BudgetExceeded);
    closed(&low);
    let exact = budget(source,0,token,peak)?;
    let e = execute(source,448,&exact,token,true,|_| {},|| state.request_cancel()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(exact.snapshot().high_water,peak);
    closed(&exact);
    std::println!("代数投影 448 位占用长度受控峰值 {peak} 字节");
    Ok(())
}
