use super::super::{
    entry::{budget, execute}, evaluate::evaluate, result, source::Source,
};
use crate::{
    DirectedFragment, PublishedRegion, PublishedRegionRef, algebraic::offset_published_region,
    intersect_published_boundaries, publish_integer_contours, region_boolean::WORKING_SET_LIMIT,
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage, Result};
use cosmos_numeric::dyadic::DyadicContext;
use cosmos_runtime::{LedgerState, ResourceLedger};

const EMPTY: CancellationToken<'static> = CancellationToken::empty();

fn rect() -> Result<PublishedRegion> {
    let p = [[0, 0], [7, 0], [7, 5], [0, 5]];
    let edges = core::array::from_fn::<_, 4, _>(|i| DirectedFragment::Segment {
        start: p[i], end: p[(i+1)%4],
    });
    publish_integer_contours(&[&edges], None, EMPTY, 0)
}

fn sealed(ledger: &ResourceLedger) {
    let s = ledger.snapshot();
    assert_eq!((s.state, s.used, s.pending), (LedgerState::Sealed, s.exit, 0));
}

#[test]
fn evidence_cannot_move_to_an_equal_but_distinct_region_or_curve_set() -> Result<()> {
    let r = rect()?;
    let a = offset_published_region(&r, 2, EMPTY)?;
    let b = offset_published_region(&r, 2, EMPTY)?;
    let first = intersect_published_boundaries([PublishedRegionRef::Algebraic(&a); 2], EMPTY, 0)?;
    let other = intersect_published_boundaries([PublishedRegionRef::Algebraic(&b); 2], EMPTY, 0)?;
    for (source, another) in [
        (Source::Algebraic(&a), Source::Algebraic(&b)),
        (Source::Curves(&first.curves), Source::Curves(&other.curves)),
    ] {
        let ledger = budget(source, 0, EMPTY, WORKING_SET_LIMIT)?;
        {
            let ctx = DyadicContext::new(96, &ledger, EMPTY);
            let cert = evaluate(source, 32, &ctx, &ledger, true, EMPTY)?.unwrap();
            assert!(cert.satisfies(&ctx)?);
            let mut words = std::vec![0; result::encode(&cert, None, EMPTY)?];
            result::encode(&cert, Some(&mut words), EMPTY)?;
            result::check(&words, source, 32, &cert, &ctx, EMPTY)?;
            let error = result::check(&words, another, 32, &cert, &ctx, EMPTY).unwrap_err();
            assert_eq!(error.code, ErrorCode::CandidateRejected);
        }
        ledger.seal()?;
        let ledger = budget(source, 0, EMPTY, WORKING_SET_LIMIT)?;
        let err = execute(source, 32, &ledger, EMPTY, true,
            |words| *words.last_mut().unwrap() ^= 1, || panic!("不得提交")).err().unwrap();
        assert_eq!(err.code, ErrorCode::CandidateRejected);
        sealed(&ledger);
    }
    Ok(())
}

#[test]
fn original_owner_is_counted_and_late_failures_refund_wide_scratch() -> Result<()> {
    let base = rect()?;
    let r = offset_published_region(&base, 2, EMPTY)?;
    let contacts = intersect_published_boundaries([PublishedRegionRef::Algebraic(&r); 2], EMPTY, 0)?;
    for source in [Source::Algebraic(&r), Source::Curves(&contacts.curves)] {
        let state = CancellationState::new();
        let cancel = state.token();
        let full = budget(source, 0, cancel, WORKING_SET_LIMIT)?;
        let (words, cost) = execute(source, 256, &full, cancel, true, |_| {}, || {})?;
        let bytes = if source.is_region() {
            let [page, control, seed, owner] = r.borrowed_allocation_ranges()?;
            assert_eq!([seed, owner], base.borrowed_allocation_ranges()?);
            let storage = core::mem::size_of_val(&r) + (page[1] - page[0]) + (control[1] - control[0]);
            storage as u64 + base.borrowed_bytes()? - core::mem::size_of::<PublishedRegion>() as u64
        } else { contacts.curves.borrowed_bytes()? };
        assert_eq!(cost.borrowed_bytes, bytes + cancel.borrowed_state_bytes() as u64);
        assert_eq!(full.snapshot().state, LedgerState::ClosedWithResult);
        assert_eq!(words.allocation_bytes(), cost.result_allocation_bytes);
        let peak = cost.peak_controlled_bytes;
        drop(words);
        let low = budget(source, 0, cancel, peak - 1)?;
        let err = execute(source, 256, &low, cancel, true, |_| {}, || panic!("不得交付")).err().unwrap();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        sealed(&low);
        for stage in [ErrorStage::CandidateValidation, ErrorStage::Commit] {
            let state = CancellationState::new();
            let allowed = budget(source, 0, state.token(), peak)?;
            let err = execute(source, 256, &allowed, state.token(), true,
                |_| { if stage == ErrorStage::CandidateValidation { state.request_cancel(); } },
                || { if stage == ErrorStage::Commit { state.request_cancel(); } },
            ).err().unwrap();
            assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(stage)));
            sealed(&allowed);
        }
        std::println!("代数度量含面积={} 峰值 {peak} 字节", source.is_region());
    }
    Ok(())
}
