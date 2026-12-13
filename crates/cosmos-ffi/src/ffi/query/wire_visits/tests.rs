use super::*;
use crate::{context::WORKING_LIMIT, status::{BUDGET, OK}};
use cosmos_api::{
    CancellationState, ContourClosure::Open, DirectedContour, DirectedFragment, ErrorCode,
    Region, WireSet, union_round_supports,
};

fn wire(blank: bool) -> WireSet {
    let path = DirectedContour {
        fragments: &[DirectedFragment::Segment { start: [0, 0], end: [8, 0] }], closure: Open,
    };
    WireSet::from_directed_contours(if blank { &[] } else { core::slice::from_ref(&path) }).unwrap()
}

fn submit(context: &mut Context, line: Handle, region: Handle, h: &mut Handle) -> Status {
    // Safety：本线程同步独占上下文及单独对齐可写的句柄输出。
    unsafe { cosmos_v1_trace_wire_visits(std::ptr::from_mut(context).cast(), line, region, h) }
}

#[test]
fn only_visit_buffers_stay_resident_and_release_as_one() {
    let mut context = Context::new(0).unwrap();
    let baseline = context.outer(0, 0).unwrap();
    for (blank, empty) in [(false, false), (true, false), (false, true), (true, true)] {
        let a = context.publish_work(Object::Wire(wire(blank)), 0).unwrap();
        let target = if empty {
            Object::AlgebraicRegion(union_round_supports(&[]).unwrap())
        } else {
            Object::Region(Region::rectangle([0,0], [8,8]).unwrap())
        };
        let b = context.publish_work(target, 0).unwrap();
        let mut h = 0;
        assert_eq!(submit(&mut context, a, b, &mut h), OK);
        for source in [b,a] { context.release(source).unwrap(); }
        let storage = context.get(h).unwrap().storage().unwrap();
        assert!(storage.ranges.iter().all(|v| v[0] == v[1]));
        assert_eq!(storage.exclusive == 0, blank && empty);
        assert_eq!(context.outer(0,0).unwrap(), baseline + storage.exclusive);
        let Object::WireVisits(report) = context.get(h).unwrap() else { panic!() };
        assert_eq!(report.is_empty(), blank);
        assert_eq!(report.piece_count(), if empty { 0 } else { 4 });
        if !blank { assert_eq!(report.get(0).unwrap().source, 0); }
        context.release(h).unwrap();
        assert_eq!(context.outer(0,0).unwrap(), baseline);
    }
}

#[test]
fn state_transfer_and_budget_rejection_leave_output_untouched() {
    let r = Region::rectangle([0,0], [8,8]).unwrap();
    let w = wire(false);
    let state = CancellationState::new();
    let t = state.token();
    let run = |outer| bridge::trace_wire_visits(&w, (&r).into(), outer, t);
    assert_eq!(run(0).err().unwrap().code, ErrorCode::InternalInvariantViolation);
    assert_eq!(run(t.borrowed_state_bytes() as u64).unwrap().len(), 1);
    assert_eq!(run(WORKING_LIMIT).err().unwrap().code, ErrorCode::BudgetExceeded);
    state.request_cancel();
    assert_eq!(run(WORKING_LIMIT).err().unwrap().code, ErrorCode::Cancelled);
    let mut context = Context::new(0).unwrap();
    let a = context.publish_work(Object::Wire(w), 0).unwrap();
    let b = context.publish_work(Object::Region(r), 0).unwrap();
    let mut h = 0;
    assert_eq!(submit(&mut context, a, b, &mut h), OK);
    context.leave_test_budget(0);
    let mut out = 93;
    assert_eq!(submit(&mut context, a, b, &mut out), BUDGET);
    // Safety：同线程有效上下文，片号输出与其余借用互斥。
    let rc = unsafe { cosmos_v1_wire_visit_hit(std::ptr::from_mut(&mut context).cast(), h, 0, 0, 0, &mut out) };
    assert_eq!(rc, BUDGET);
    assert_eq!(out, 93);
    for source in [a,b,h] { context.release(source).unwrap(); }
}

#[test]
fn visit_measure_transfers_the_live_report_and_cancel_once() {
    let region = Region::rectangle([0,0], [8,8]).unwrap();
    let report = cosmos_api::trace_wire_visits(&wire(false), &region).unwrap();
    let state = CancellationState::new();
    let token = state.token();
    let run = |outer| bridge::measure_wire_visits(
        &report, 0..1, cosmos_api::WireLengthScope::Boundary, 16, outer, token,
    );
    assert_eq!(run(0).err().unwrap().code, ErrorCode::InternalInvariantViolation);
    assert!(run(token.borrowed_state_bytes() as u64).is_ok());
    assert_eq!(run(WORKING_LIMIT).err().unwrap().code, ErrorCode::BudgetExceeded);

    let mut context = Context::new(0).unwrap();
    let base = context.outer(0,0).unwrap();
    let h = context.publish_work(Object::WireVisits(report), 0).unwrap();
    let live = context.outer(0,0).unwrap();
    assert!(live > base);
    let measure = |context: &mut Context, out: &mut Handle| {
        // Safety：独占本次上下文，输出独立且可写，调用内同步借用。
        unsafe { super::length::cosmos_v1_measure_wire_visits(
            std::ptr::from_mut(context).cast(), h, 0, 1, 2, 0, 16, out,
        ) }
    };
    let mut out = 0;
    assert_eq!(measure(&mut context, &mut out), OK);
    let Object::WireLength(result) = context.get(out).unwrap() else { panic!() };
    assert_eq!(context.outer(0,0).unwrap(), live + result.allocation_bytes());
    context.release(out).unwrap();
    assert_eq!(context.outer(0,0).unwrap(), live);
    context.leave_test_budget(0);
    out = 93;
    assert_eq!(measure(&mut context, &mut out), BUDGET);
    assert_eq!(out, 93);
    assert!(matches!(context.get(h), Ok(Object::WireVisits(_))));
    context.release(h).unwrap();
}
