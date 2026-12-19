use crate::ffi::test_context::Opened;
use super::{POINT, Point, SEGMENT, Support, TRACE_EXTRA, cosmos_v1_trace_round_union, live_bytes};
use crate::{
    abi::{Handle, MAX_GRID_BATCH}, allocations::range_size,
    ffi::advanced::round_trace::{cosmos_v1_round_trace_sources, cosmos_v1_take_round_region},
    object::Object, status::{ARGUMENT, BUDGET, LIMIT, OK},
};

const ZERO: Point = Point { x: 0, y: 0 };
const A: Support = Support {
    start: ZERO, end: Point { x: 10, y: 0 }, center: ZERO, kind: SEGMENT, diameter_nm: 4,
};
const B: Support = Support {
    start: Point { x: 4, y: 0 }, end: Point { x: 14, y: 0 }, ..A
};

fn trace(context: &mut Opened, input: &[Support], out: &mut Handle) -> u32 {
    let n = u32::try_from(input.len()).unwrap();
    // Safety：独占存活上下文，整片已初始化，独立可写的句柄和输入均保持至返回。
    unsafe { cosmos_v1_trace_round_union(context.raw(), input.as_ptr(), n, out) }
}

fn take(context: &mut Opened, report: Handle, out: &mut Handle) -> u32 {
    // Safety：借用同线程的存活上下文和独立有效的单项可写输出。
    unsafe { cosmos_v1_take_round_region(context.raw(), report, out) }
}

#[test]
fn moves_only_the_exact_region_and_returns_the_directory_and_knots() {
    let mut context = Opened::new();
    let base = context.with(|live| live.outer(0, 0).unwrap());
    let mut report = 0;
    assert_eq!(trace(&mut context, &[A, B], &mut report), OK);
    let (storage,retained) = context.with(|context| {
        let storage = context.get(report).unwrap().storage().unwrap();
        let bytes = storage.ranges.map(|r| range_size(r).unwrap());
        let retained = bytes[..4].iter().sum::<u64>();
        assert!(retained > 0 && bytes[4..6].iter().sum::<u64>() > 0 && bytes[6..].iter().sum::<u64>() > 0);
        assert_eq!(context.outer(0, 0).unwrap(), base + bytes.iter().sum::<u64>());
        (storage,retained)
    });
    let mut area = 0;
    assert_eq!(take(&mut context, report, &mut area), OK);
    assert_ne!(area, report);
    context.with(|context| {
        assert!(context.get(report).is_err());
        let moved = context.get(area).unwrap().storage().unwrap();
        assert_eq!(storage.ranges[..4], moved.ranges[..4]);
        assert_eq!(context.outer(0, 0).unwrap(), base + retained);
        context.release(area).unwrap();
        assert_eq!(context.outer(0, 0).unwrap(), base);
    });
    assert_eq!(trace(&mut context, &[A], &mut report), OK);
    context.with(|context| {
        context.release(report).unwrap();
        assert_eq!(context.outer(0, 0).unwrap(), base);
    });
}

#[test]
fn rejected_transfer_and_oversize_read_preserve_the_report() {
    let mut context = Opened::new();
    let mut h = 0;
    let pad = Support { kind: POINT, ..A };
    assert_eq!(trace(&mut context, &[pad], &mut h), OK);
    let mut ids = vec![71u32; MAX_GRID_BATCH + 1];
    // Safety：完整超限缓冲确实存在且与本次独占上下文分离，错误只在逻辑项数。
    let status = unsafe { cosmos_v1_round_trace_sources(
        context.raw(), h, 0, 0, 0, ids.len() as u32, ids.as_mut_ptr(),
    ) };
    assert_eq!(status, LIMIT);
    assert!(ids.iter().all(|&v| v == 71));
    let before = context.with(|context| {
        context.leave_test_budget(0);
        let before = context.outer(0, 0).unwrap();
        before
    });
    let mut output = 37;
    assert_eq!(take(&mut context, h, &mut output), BUDGET);
    assert_eq!(output, 37);
    context.with(|context| {
        assert_eq!(context.outer(0, 0).unwrap(), before);
        let Object::RoundTrace(value) = context.get(h).unwrap() else { unreachable!() };
        assert_eq!(value.span(0, 0).unwrap().sources, &[0]);
        context.release(h).unwrap();
    });
}

#[test]
fn charges_the_full_conversion_before_decode_and_keeps_failure_atomic() {
    let invalid = [A, Support { kind: u32::MAX, ..B }];
    let full = live_bytes(2).unwrap() + TRACE_EXTRA + 2 * size_of::<cosmos_api::RoundSupport>() as u64;
    for (short, expected) in [(1, BUDGET), (0, ARGUMENT)] {
        let mut context = Opened::new();
        let before = context.with(|context| {
            context.leave_test_budget(full - short);
            let before = context.outer(0, 0).unwrap();
            before
        });
        let mut out = 99;
        assert_eq!(trace(&mut context, &invalid, &mut out), expected);
        assert_eq!(trace(&mut context, &[A, B], &mut out), BUDGET);
        context.with(|live| assert_eq!(live.outer(0, 0).unwrap(), before));
        assert_eq!(out, 99);
    }
}
