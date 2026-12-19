use super::{
    wire_runs::{Query, budget, execute}, wire_runs_check::check,
};
use crate::{
    DirectedFragment, PublishedRegion, PublishedRegionRef, WireLengthScope as Scope, publish_integer_contours,
    published_region_connectivity, region_boolean::WORKING_SET_LIMIT, trace_wire_sources,
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage, Result};
use cosmos_intersection::ContourClosure::{Open,Closed};
use cosmos_runtime::{LedgerState, ResourceLedger};
use cosmos_support_checker::{DirectedContour, DirectedFragment as WireEdge, publish_integer_support};

const EMPTY: CancellationToken<'static> = CancellationToken::empty();

fn board() -> Result<PublishedRegion> {
    let p = [[0, 0], [7, 0], [7, 5], [0, 5]];
    let edges = core::array::from_fn::<_,4,_>(|i| DirectedFragment::Segment {
        start: p[i], end: p[(i+1)%4],
    });
    publish_integer_contours(&[&edges], None, EMPTY, 0)
}

fn reject(q: &Query<'_>, words: &[u64]) {
    assert_eq!(check(q, words, EMPTY).unwrap_err().code, ErrorCode::CandidateRejected);
}

#[test]
fn only_the_wrapped_maximal_component_or_the_canonical_whole_ring_can_pass() -> Result<()> {
    let r = board()?;
    let index = published_region_connectivity(PublishedRegionRef::Legacy(&r), EMPTY, 0)?;
    let p = [[2,1],[9,1],[9,3],[2,3]];
    let edges = core::array::from_fn::<_,4,_>(|i| WireEdge::Segment {
        start:p[i],end:p[(i+1)%4],
    });
    let wire = publish_integer_support(&[DirectedContour { fragments:&edges,closure:Closed }], EMPTY, 0)?;
    let trace = trace_wire_sources(&wire, &index, EMPTY, 0)?;
    let order = trace.source_order(EMPTY, 0)?;
    let q = Query::new(&order, 0, Scope::Material, EMPTY)?;
    assert_eq!(q.cells,12);
    check(&q,&[8,2],EMPTY)?;
    for bad in [&[0,2,8,11][..], &[8,1], &[7,2], &[8,2,9,11], &[8,2,10,3], &[u64::MAX,2], &[]] {
        reject(&q,bad);
    }
    let report = crate::published_wire_visits(&wire, PublishedRegionRef::Legacy(&r), EMPTY, 0)?;
    let owned = Query::new(&report, 0, Scope::Material, EMPTY)?;
    check(&owned, &[8,2], EMPTY)?;
    for bad in [&[0,2,8,11][..], &[8,1], &[7,2], &[0,11], &[]] { reject(&owned, bad); }
    let all = Query::new(&order,0,Scope::All,EMPTY)?;
    check(&all,&[0,11],EMPTY)?;
    reject(&all,&[1,0]);
    reject(&all,&[0,4,5,11]);
    reject(&all,&[0,11,11,11]);
    Ok(())
}

fn sealed(ledger: &ResourceLedger) {
    let s = ledger.snapshot();
    assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
}

#[test]
fn isolated_points_order_and_borrowed_cost_survive_only_real_coverage() -> Result<()> {
    let r = board()?;
    let index = published_region_connectivity(PublishedRegionRef::Legacy(&r), EMPTY, 0)?;
    let wire = publish_integer_support(&[DirectedContour {
        fragments:&[WireEdge::Segment {start:[-2,1],end:[9,1]}],closure:Open,
    }], EMPTY, 0)?;
    let trace = trace_wire_sources(&wire, &index, EMPTY, 0)?;
    let order = trace.source_order(EMPTY, 0)?;
    let state = CancellationState::new();
    let cancel = state.token();
    let make = || Query::new(&order, 0, Scope::Boundary, cancel);
    let q = make()?;
    assert_eq!(q.cells,7);
    check(&q,&[2,2,4,4],EMPTY)?;
    for bad in [&[2,2,4][..], &[2,4], &[2,2], &[4,4,2,2], &[4,2], &[2,2,4,4,6,6]] {
        reject(&q,bad);
    }
    let full = budget(&q,cancel,0,WORKING_SET_LIMIT)?;
    let result = execute(q,cancel,&full,|| {})?;
    assert_eq!(result.cells(0),Some([2,2]));
    assert_eq!(result.cells(1),Some([4,4]));
    let peak = full.snapshot().high_water;
    assert_eq!(full.snapshot().borrowed,order.borrowed_bytes()?+cancel.borrowed_state_bytes() as u64);
    assert_eq!(full.snapshot().state,LedgerState::ClosedWithResult);
    let q = make()?;
    let low = budget(&q,cancel,0,peak-1)?;
    let err = execute(q,cancel,&low,|| panic!("不得提交")).err().unwrap();
    assert_eq!(err.code,ErrorCode::BudgetExceeded);
    sealed(&low);
    let q = make()?;
    let stop = budget(&q,cancel,0,peak)?;
    let err = execute(q,cancel,&stop,|| state.request_cancel()).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water,peak);
    sealed(&stop);
    assert!(order.get(2).is_some());
    std::println!("连续命中区间受控峰值 {peak} 字节");
    Ok(())
}
