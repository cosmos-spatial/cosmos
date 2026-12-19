use crate::ffi::test_context::Opened;
use super::{
    CONTROL, Handle, Object, RegionCoverage, RegionRef, Status, bridge,
    cosmos_v1_region_coverage, cosmos_v1_take_coverage_region, cosmos_v1_trace_region_coverage,
};
use crate::{
    allocations::range_size, context::WORKING_LIMIT, status::{BUDGET, HANDLE, OK},
};
use cosmos_api::{CancellationState, ErrorCode, Region};
use std::mem::size_of;

fn request(context: &mut Opened, rows: &[Handle], trace: bool, out: &mut Handle) -> Status {
    let count = u32::try_from(rows.len()).unwrap();
    let run = if trace { cosmos_v1_trace_region_coverage } else { cosmos_v1_region_coverage };
    // Safety：在创建线程独占活上下文，单一只读输入和独占输出有效、互斥且与上下文分离。
    unsafe { run(context.raw(), rows.as_ptr(), count, 0, 2, out) }
}

fn take(context: &mut Opened, report: Handle, out: &mut Handle) -> Status {
    // Safety：本线程持有唯一的活上下文借用和独占的有效单项输出。
    unsafe { cosmos_v1_take_coverage_region(context.raw(), report, out) }
}

#[test]
fn both_return_types_admit_logical_rows_before_examining_handles() {
    let needed = CONTROL + 3 * (size_of::<Handle>() + size_of::<RegionRef<'_>>()) as u64;
    for (short, expected) in [(1, BUDGET), (0, HANDLE)] {
        let mut context = Opened::new();
        context.with(|live| live.leave_test_budget(needed - short));
        for trace in [false, true] {
            let mut out = 89;
            assert_eq!(request(&mut context, &[0; 3], trace, &mut out), expected);
            assert_eq!(out, 89);
        }
    }
}

#[test]
fn one_cancel_state_moves_from_the_bridge_even_with_an_empty_family() {
    let state = CancellationState::new();
    let token = state.token();
    let bytes = token.borrowed_state_bytes() as u64;
    let direct = |outer| bridge::region_coverage(&[], RegionCoverage::Odd, outer, token);
    let traced = |outer| bridge::trace_region_coverage(&[], RegionCoverage::Odd, outer, token);
    for (outer, code) in [(0, ErrorCode::InternalInvariantViolation), (WORKING_LIMIT, ErrorCode::BudgetExceeded)] {
        assert_eq!(direct(outer).err().unwrap().code, code);
        assert_eq!(traced(outer).err().unwrap().code, code);
    }
    assert!(direct(bytes).unwrap().is_empty());
    assert!(traced(bytes).unwrap().is_empty());
    state.request_cancel();
    assert_eq!(direct(bytes).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(traced(bytes).err().unwrap().code, ErrorCode::Cancelled);
}

#[test]
fn repeated_positions_keep_real_depth_but_only_charge_one_physical_union() {
    let mut context = Opened::new();
    let (base,a,b) = context.with(|context| {
        let base = context.outer(0, 0).unwrap();
        let mut plate = |x| {
            let region = Region::rectangle([x, 0], [x + 8, 6]).unwrap();
            context.publish_work(Object::Region(region), 0).unwrap()
        };
        let (a, b) = (plate(0), plate(4));
        (base,a,b)
    });
    let rows = [a, b, a, b];
    let mut h = 0;
    assert_eq!(request(&mut context, &rows, true, &mut h), OK);
    let (ranges,bytes) = context.with(|context| {
        context.release(a).unwrap();
        context.release(b).unwrap();
        let report = context.get(h).unwrap();
        let Object::CoverageTrace(value) = report else { panic!() };
        let piece = (0..value.boundary_piece_count()).find(|&p| value.span_count(p) == Some(3)).unwrap();
        let mid = value.span(piece, 1).unwrap();
        assert_eq!((mid.left_depth, mid.right_depth, mid.source_count()), (4, 0, 4));
        let ranges = report.storage().unwrap().ranges;
        let bytes = ranges.map(|r| range_size(r).unwrap());
        for group in [&bytes[..4], &bytes[4..6], &bytes[6..]] {
            assert!(group.iter().sum::<u64>() > 0);
        }
        assert_eq!(context.outer(0, 0).unwrap(), base + bytes.iter().sum::<u64>());
        (ranges,bytes)
    });
    let mut area = 0;
    assert_eq!(take(&mut context, h, &mut area), OK);
    context.with(|context| {
        assert_eq!(context.get(area).unwrap().storage().unwrap().ranges[..4], ranges[..4]);
        assert_eq!(context.outer(0, 0).unwrap(), base + bytes[..4].iter().sum::<u64>());
        context.release(area).unwrap();
        assert_eq!(context.outer(0, 0).unwrap(), base);
    });
}
