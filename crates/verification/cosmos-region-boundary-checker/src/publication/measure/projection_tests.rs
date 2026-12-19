use super::{
    entry::{budget, execute}, evaluate::evaluate, projection::enclose, result, source::Source,
};
use crate::{
    Disk, LineProjectionFrame, PublishedLineProjection, project_published_region,
    publication::publish_disk_union, region_boolean::WORKING_SET_LIMIT,
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage, Result};
use cosmos_numeric::dyadic::DyadicContext;
use cosmos_pointset::{Point, RawPoint32};
use cosmos_runtime::{LedgerState, ResourceLedger};

const CANCEL: CancellationToken<'static> = CancellationToken::empty();

fn sample() -> Result<PublishedLineProjection> {
    let center = Point::try_from_i32(RawPoint32::new(3, -7))?;
    let disk = publish_disk_union(&[Disk { center, diameter_nm: 11 }], CANCEL, 0)?;
    let frame = LineProjectionFrame::from_integers([1, -2], [-2, 1]);
    Ok(project_published_region(&disk, frame, CANCEL, 0)?.0)
}

fn sealed(ledger: &ResourceLedger) {
    let snapshot = ledger.snapshot();
    assert_eq!(snapshot.state, LedgerState::Sealed);
    assert_eq!(snapshot.pending, 0);
    assert_eq!(snapshot.used, snapshot.exit);
}

#[test]
fn disjoint_enclosures_rebinding_and_mutated_actual_words_are_rejected() -> Result<()> {
    let a = sample()?;
    let b = sample()?;
    let source = Source::Projection(&a);
    let ledger = budget(source, 0, CANCEL, WORKING_SET_LIMIT)?;
    {
        let ctx = DyadicContext::new(128, &ledger, CANCEL);
        for (x, y) in [(1, 2), (2, 1)] {
            let err = enclose(&ctx, ctx.unsigned(x)?, ctx.unsigned(y)?).err().unwrap();
            assert_eq!(err.code, ErrorCode::CandidateRejected);
        }
        let cert = evaluate(source, 64, &ctx, &ledger, true, CANCEL)?.unwrap();
        assert!(cert.area.is_none() && cert.satisfies(&ctx)?);
        let mut words = vec![0; result::encode(&cert, None, CANCEL)?];
        result::encode(&cert, Some(&mut words), CANCEL)?;
        result::check(&words, source, 64, &cert, &ctx, CANCEL)?;
        let err = result::check(&words, Source::Projection(&b), 64, &cert, &ctx, CANCEL).unwrap_err();
        assert_eq!(err.code, ErrorCode::CandidateRejected);
    }
    ledger.seal()?;
    for index in [1, 2, 4, 7] {
        let ledger = budget(source, 0, CANCEL, WORKING_SET_LIMIT)?;
        let err = execute(source, 64, &ledger, CANCEL, true,
            |words| words[index] ^= 1, || panic!("篡改后不得移交"),
        ).err().unwrap();
        assert_eq!(err.code, ErrorCode::CandidateRejected);
        sealed(&ledger);
    }
    Ok(())
}

#[test]
fn projection_measure_counts_the_owner_and_returns_every_charge_on_failure() -> Result<()> {
    let projection = sample()?;
    let source = Source::Projection(&projection);
    let state = CancellationState::new();
    let token = state.token();
    let make = |limit| budget(source, 117, token, limit);
    let full = make(WORKING_SET_LIMIT)?;
    let (words, cost) = execute(source, 256, &full, token, true, |_| {}, || {})?;
    assert_eq!(cost.borrowed_bytes, projection.allocation_bytes() + core::mem::size_of_val(&projection) as u64
        + token.borrowed_state_bytes() as u64);
    assert_eq!(cost.edge_count, 1);
    assert_eq!(full.snapshot().state, LedgerState::ClosedWithResult);
    assert_eq!(cost.result_allocation_bytes, words.allocation_bytes());
    drop(words);
    let peak = cost.peak_controlled_bytes;
    std::println!("闭投影量测样本峰值 {peak}");
    let exact = make(peak)?;
    execute(source, 256, &exact, token, true, |_| {}, || {})?;
    let low = make(peak - 1)?;
    let err = execute(source, 256, &low, token, true, |_| {}, || panic!("不得签发")).err().unwrap();
    assert_eq!(err.code, ErrorCode::BudgetExceeded);
    sealed(&low);
    for stage in [ErrorStage::CandidateValidation, ErrorStage::Commit] {
        let state = CancellationState::new();
        let ledger = budget(source, 117, state.token(), peak)?;
        let err = execute(source, 256, &ledger, state.token(), true,
            |_| { if stage == ErrorStage::CandidateValidation { state.request_cancel(); } },
            || { if stage == ErrorStage::Commit { state.request_cancel(); } },
        ).err().unwrap();
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(stage)));
        sealed(&ledger);
    }
    Ok(())
}
