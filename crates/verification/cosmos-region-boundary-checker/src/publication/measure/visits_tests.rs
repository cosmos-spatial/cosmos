use super::{
    WireLengthScope, entry::{budget, execute}, evaluate::evaluate, result, source::Source, visits::Window,
};
use crate::{
    DirectedFragment, PublishedRegionRef, publish_integer_contours, published_region_connectivity,
    region_boolean::WORKING_SET_LIMIT, trace_wire_sources,
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage, Result};
use cosmos_intersection::ContourClosure;
use cosmos_numeric::dyadic::DyadicContext;
use cosmos_runtime::{LedgerState, ResourceLedger};
use cosmos_support_checker::{DirectedContour, DirectedFragment as WireEdge, publish_integer_support};

const EMPTY: CancellationToken<'static> = CancellationToken::empty();

fn sealed(ledger: &ResourceLedger) {
    let s = ledger.snapshot();
    assert_eq!((s.state, s.used, s.pending), (LedgerState::Sealed, s.exit, 0));
}

#[test]
fn binding_includes_order_rows_and_scope_and_budget_includes_original_owners() -> Result<()> {
    let p = [[0, 0], [7, 0], [7, 5], [0, 5]];
    let edges = core::array::from_fn::<_,4,_>(|i| DirectedFragment::Segment {
        start: p[i], end: p[(i+1)%4],
    });
    let region = publish_integer_contours(&[&edges], None, EMPTY, 0)?;
    let index = published_region_connectivity(PublishedRegionRef::Legacy(&region), EMPTY, 0)?;
    let wire = publish_integer_support(&[DirectedContour {
        fragments: &[WireEdge::Segment { start: [-2,1], end: [9,1] }],
        closure: ContourClosure::Open,
    }], EMPTY, 0)?;
    let trace = trace_wire_sources(&wire, &index, EMPTY, 0)?;
    let order = trace.source_order(EMPTY, 0)?;
    let other = trace.source_order(EMPTY, 0)?;
    assert_eq!(order.len(), 3);
    let q = Window::new(&order, 0..3, WireLengthScope::Interior, EMPTY)?;
    let report = crate::published_wire_visits(&wire, PublishedRegionRef::Legacy(&region), EMPTY, 0)?;
    let source = Source::Visits(&q);
    let ledger = budget(source, 0, EMPTY, WORKING_SET_LIMIT)?;
    {
        let ctx = DyadicContext::new(96, &ledger, EMPTY);
        let cert = evaluate(source, 32, &ctx, &ledger, true, EMPTY)?.unwrap();
        assert!(cert.satisfies(&ctx)?);
        let mut words = std::vec![0; result::encode(&cert, None, EMPTY)?];
        result::encode(&cert, Some(&mut words), EMPTY)?;
        result::check(&words, source, 32, &cert, &ctx, EMPTY)?;
        // 即使同值，报告、目录、行范围或条件不同均不得复用证据。
        for alt in [
            Window::new(&report, 0..3, WireLengthScope::Interior, EMPTY)?,
            Window::new(&other, 0..3, WireLengthScope::Interior, EMPTY)?,
            Window::new(&order, 1..2, WireLengthScope::Interior, EMPTY)?,
            Window::new(&order, 0..3, WireLengthScope::Material, EMPTY)?,
        ] {
            let err = result::check(&words, Source::Visits(&alt), 32, &cert, &ctx, EMPTY).unwrap_err();
            assert_eq!(err.code, ErrorCode::CandidateRejected);
        }
    }
    ledger.seal()?;
    let state = CancellationState::new();
    let cancel = state.token();
    let (length, measured) = report.measure_length(0..3, WireLengthScope::Interior, 32, cancel, 0)?;
    assert_eq!(measured.edge_count, 3);
    assert_eq!(measured.borrowed_bytes, core::mem::size_of_val(&report) as u64
        + report.allocation_bytes()? + cancel.borrowed_state_bytes() as u64);
    drop((length, report));
    let full = budget(source, 0, cancel, WORKING_SET_LIMIT)?;
    let (words, cost) = execute(source, 256, &full, cancel, true, |_| {}, || {})?;
    assert_eq!(cost.borrowed_bytes, order.borrowed_bytes()? + cancel.borrowed_state_bytes() as u64);
    assert!(cost.borrowed_bytes > wire.borrowed_bytes()? + region.borrowed_bytes()? + core::mem::size_of_val(&index) as u64 + core::mem::size_of_val(&order) as u64);
    assert_eq!(full.snapshot().state, LedgerState::ClosedWithResult);
    let peak = cost.peak_controlled_bytes;
    drop(words);
    let low = budget(source, 0, cancel, peak - 1)?;
    let err = execute(source, 256, &low, cancel, true, |_| {}, || panic!("不得交付")).err().unwrap();
    assert_eq!(err.code, ErrorCode::BudgetExceeded);
    sealed(&low);
    let tamper = budget(source, 0, cancel, peak)?;
    let err = execute(source, 256, &tamper, cancel, true,
        |w| *w.last_mut().unwrap() ^= 1, || panic!("不得交付")).err().unwrap();
    assert_eq!(err.code, ErrorCode::CandidateRejected);
    sealed(&tamper);
    for stage in [ErrorStage::CandidateValidation, ErrorStage::Commit] {
        let stop = CancellationState::new();
        let allowed = budget(source, 0, stop.token(), peak)?;
        let err = execute(source, 256, &allowed, stop.token(), true,
            |_| { if stage == ErrorStage::CandidateValidation { stop.request_cancel(); } },
            || { if stage == ErrorStage::Commit { stop.request_cancel(); } },
        ).err().unwrap();
        assert_eq!((err.code,err.stage), (ErrorCode::Cancelled,Some(stage)));
        sealed(&allowed);
    }
    std::println!("行程长度受控峰值 {peak} 字节");
    Ok(())
}
