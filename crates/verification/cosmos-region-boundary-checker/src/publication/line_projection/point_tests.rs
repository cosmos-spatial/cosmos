use super::{
    entry::{borrowed_bytes, control, execute}, parts::{self, Parts}, point_source::Points,
    curve_source::Curves, source::Source, tests::{AXIS, CANCEL, clean},
};
use crate::region_boolean::WORKING_SET_LIMIT;
use cosmos_foundation::{CancellationState, ErrorCode, ErrorStage};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_runtime::ResourceLedger;

#[test]
fn point_value_has_no_borrowed_allocation_and_aborts_without_a_partial_owner() {
    let p = Point::try_from_i32(RawPoint32::new(-1_000_000_000, 1_000_000_000)).unwrap();
    let parts = Parts::new(None, Curves::Empty, Points::Single(p)).unwrap();
    let source = Source::Parts(&parts);
    assert_eq!(borrowed_bytes(source, AXIS, CANCEL).unwrap(), 0);
    let state = CancellationState::new();
    let token = state.token();
    let (projection, cost) = AXIS.project_point_with_cost(p, token).unwrap();
    assert_eq!(projection.interval_count(), 1);
    assert_eq!(cost.borrowed_bytes, token.borrowed_state_bytes() as u64);
    let peak = cost.peak_controlled_bytes;
    println!("单点投影内部样本峰值 {peak}");
    let fixed = control(parts::control(0).unwrap()).unwrap();
    let ledger = |limit| ResourceLedger::new(cost.borrowed_bytes, fixed, limit, WORKING_SET_LIMIT).unwrap();
    let tight = ledger(peak - 1);
    let err = execute(source, AXIS, &tight, token, |_| {}, |_| {}, || {}).err().unwrap();
    assert_eq!(err.code, ErrorCode::BudgetExceeded);
    clean(&tight);
    let exact = ledger(peak);
    let attempt = execute(source, AXIS, &exact, token, |_| {}, |_| {}, || { state.request_cancel(); });
    let err = attempt.err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    clean(&exact);
}
