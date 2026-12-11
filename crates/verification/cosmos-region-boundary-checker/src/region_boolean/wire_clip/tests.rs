use super::*;
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::{ArcDirection::Counterclockwise, ContourClosure::{Closed, Open}};
use cosmos_runtime::LedgerState;
use cosmos_support_checker::{DirectedContour, DirectedFragment, publish_integer_support};

mod cost;

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn line(start: [i32; 2], end: [i32; 2]) -> DirectedFragment {
    DirectedFragment::Segment { start, end }
}

fn rectangle(x0: i32, y0: i32, x1: i32, y1: i32) -> PublishedRegion {
    let points = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    let rows = core::array::from_fn::<_, 4, _>(|id| line(points[id], points[(id + 1) % 4]));
    super::super::publish_integer_contours(&[&rows], None, TOKEN, 0).unwrap()
}

fn wire(rows: &[&[DirectedFragment]], fully_closed: bool) -> PublishedSupport {
    let closure = if fully_closed { Closed } else { Open };
    let rows: Vec<_> = rows.iter().map(|fragments| DirectedContour { fragments, closure }).collect();
    publish_integer_support(&rows, TOKEN, 0).unwrap()
}

#[test]
fn ordinary_late_cancel_and_peak_budget_release_both_owners() {
    let area = rectangle(0, 0, 6, 6);
    let crossing = [line([-2, 3], [8, 3])];
    let point_only = [line([-2, 8], [0, 6])];
    let line = wire(&[&crossing, &point_only], false);
    let borrowed = borrowed_bytes(&line, &area).unwrap();
    let exit = control_bytes(0).unwrap();
    let ledger = |limit| ResourceLedger::new(borrowed, exit, limit, limit).unwrap();

    let ok = ledger(WORKING_SET_LIMIT);
    let (curves, points) = run_ordinary(&line, &area, &ok, TOKEN, || {}).unwrap();
    assert_eq!((curves.edge_count(), points.point_count()), (1, 1));
    let closed = ok.snapshot();
    assert_eq!((closed.state, closed.pending), (LedgerState::ClosedWithResult, 0));
    assert!(closed.used > exit && closed.high_water > borrowed + closed.used);

    let low = ledger(closed.high_water - 1);
    let rejected = run_ordinary(&line, &area, &low, TOKEN, || panic!("预算失败不得到达移交")).err().unwrap();
    assert_eq!(rejected.code, ErrorCode::BudgetExceeded);
    assert_eq!((low.snapshot().state, low.snapshot().used, low.snapshot().pending), (LedgerState::Sealed, exit, 0));

    let state = CancellationState::new();
    let cancelled = ledger(WORKING_SET_LIMIT);
    let rejected = run_ordinary(&line, &area, &cancelled, state.token(), || {
        let before = cancelled.snapshot();
        assert_eq!((before.state, before.used, before.pending), (LedgerState::Open, closed.used, 0));
        state.request_cancel();
    }).err().unwrap();
    assert_eq!(rejected.code, ErrorCode::Cancelled);
    let terminal = cancelled.snapshot();
    assert_eq!((terminal.state, terminal.used, terminal.pending), (LedgerState::Sealed, exit, 0));
    assert_eq!(terminal.high_water, closed.high_water);
    drop((line, area, ok));
    assert_eq!((curves.edge_count(), points.point_count()), (1, 1));
}
