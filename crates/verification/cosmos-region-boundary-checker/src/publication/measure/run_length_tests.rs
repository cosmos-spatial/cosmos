use super::{entry::{budget,execute}, evaluate::evaluate, result, run_length::Run, source::Source};
use super::super::wire_runs::{Query, budget as run_budget, execute as build_runs};
use crate::{
    DirectedFragment, PublishedRegionRef, WireLengthScope, publish_integer_contours, published_region_connectivity,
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
fn equal_length_reverse_legs_do_not_share_a_request_or_skip_directory_cost() -> Result<()> {
    let p = [[0,0],[7,0],[7,5],[0,5]];
    let edges = core::array::from_fn::<_,4,_>(|i| DirectedFragment::Segment {
        start: p[i], end: p[(i+1)%4],
    });
    let region = publish_integer_contours(&[&edges], None, EMPTY, 0)?;
    let index = published_region_connectivity(PublishedRegionRef::Legacy(&region), EMPTY, 0)?;
    let wire = publish_integer_support(&[DirectedContour {
        fragments: &[
            WireEdge::Segment {start:[-2,1],end:[9,1]},
            WireEdge::Segment {start:[9,1],end:[-2,1]},
        ],
        closure: ContourClosure::Open,
    }], EMPTY, 0)?;
    let trace = trace_wire_sources(&wire, &index, EMPTY, 0)?;
    let order = trace.source_order(EMPTY, 0)?;
    let query = Query::new(&order, 0, WireLengthScope::Material, EMPTY)?;
    let original = run_budget(&query, EMPTY, 0, WORKING_SET_LIMIT)?;
    let runs = build_runs(query, EMPTY, &original, || {})?;
    let moved = original.snapshot().used - original.snapshot().exit;
    let bytes = order.borrowed_bytes()? + core::mem::size_of_val(&runs) as u64 + moved;
    assert_eq!(runs.borrowed_bytes()?, bytes);
    let twin = order.runs(0, WireLengthScope::Material, EMPTY, 0)?;
    let report = crate::published_wire_visits(&wire, PublishedRegionRef::Legacy(&region), EMPTY, 0)?;
    let owned_query = Query::new(&report, 0, WireLengthScope::Material, EMPTY)?;
    let owned_ledger = run_budget(&owned_query, EMPTY, 0, WORKING_SET_LIMIT)?;
    let owned = build_runs(owned_query, EMPTY, &owned_ledger, || {})?;
    let snapshot = owned_ledger.snapshot();
    let resident = report.allocation_bytes()? + core::mem::size_of_val(&report) as u64;
    assert_eq!(snapshot.borrowed, resident);
    assert_eq!(snapshot.used - snapshot.exit, owned.allocation_bytes());
    let expected = resident + owned.allocation_bytes() + core::mem::size_of_val(&owned) as u64;
    assert_eq!(owned.borrowed_bytes()?, expected);
    let stop = CancellationState::new();
    let (_, cost) = owned.measure_length(1, 32, stop.token(), 0)?;
    assert_eq!(cost.borrowed_bytes, expected + stop.token().borrowed_state_bytes() as u64);
    let q = Run::new(&runs,0,EMPTY)?;
    let source = Source::Run(&q);
    assert_eq!(source.edge_count(),1);
    let ledger = budget(source, 0, EMPTY, WORKING_SET_LIMIT)?;
    {
        let ctx = DyadicContext::new(96, &ledger, EMPTY);
        let cert = evaluate(source, 32, &ctx, &ledger, true, EMPTY)?.unwrap();
        assert!(cert.satisfies(&ctx)?);
        let mut words = std::vec![0; result::encode(&cert, None, EMPTY)?];
        result::encode(&cert, Some(&mut words), EMPTY)?;
        result::check(&words, source, 32, &cert, &ctx, EMPTY)?;
        for alt in [Run::new(&runs,1,EMPTY)?, Run::new(&twin,0,EMPTY)?, Run::new(&owned,0,EMPTY)?] {
            let err = result::check(&words,Source::Run(&alt),32,&cert,&ctx,EMPTY).unwrap_err();
            assert_eq!(err.code,ErrorCode::CandidateRejected);
        }
    }
    ledger.seal()?;
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(source, 0, token, WORKING_SET_LIMIT)?;
    let (words,cost) = execute(source, 256, &full, token, true, |_| {}, || {})?;
    assert_eq!(cost.borrowed_bytes, bytes + token.borrowed_state_bytes() as u64);
    let peak = cost.peak_controlled_bytes;
    drop(words);
    let low = budget(source, 0, token, peak-1)?;
    let err = execute(source, 256, &low, token, true, |_| {}, || panic!("不得提交")).err().unwrap();
    assert_eq!(err.code,ErrorCode::BudgetExceeded);
    sealed(&low);
    let stop = budget(source, 0, token, peak)?;
    let err = execute(source, 256, &stop, token, true, |_| {}, || state.request_cancel()).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water,peak);
    sealed(&stop);
    std::println!("单段行程长度受控峰值 {peak} 字节");
    Ok(())
}
