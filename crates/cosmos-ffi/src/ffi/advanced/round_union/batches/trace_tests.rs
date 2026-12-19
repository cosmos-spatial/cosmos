use crate::ffi::test_context::Opened;
use super::{COST, Handle, RoundSupport, Support, TRACE_EXTRA, cosmos_v1_trace_round_boolean};
use crate::{
    abi::{MAX_GRID_BATCH, Point, SEGMENT}, allocations::range_size,
    ffi::advanced::round_trace::{cosmos_v1_round_boolean_sources, cosmos_v1_take_round_region},
    status::{ARGUMENT, BUDGET, LIMIT, OK},
};
use std::mem::size_of;

const LINE: Support = Support {
    start: Point { x: 0, y: 0 }, end: Point { x: 10, y: 0 }, center: Point { x: 0, y: 0 },
    kind: SEGMENT, diameter_nm: 4,
};

fn trace(context: &mut Opened, rows: &[Support; 2], out: &mut Handle) -> u32 {
    // Safety：上下文由本线程独占。两侧共享最后一行，全部完整初始化且只读。
    // 独占输出与各借用分离，上述存储在同步调用期间存活。
    unsafe { cosmos_v1_trace_round_boolean(
        context.raw(), 0, rows.as_ptr(), 2, rows[1..].as_ptr(), 1, out,
    ) }
}

#[test]
fn shared_rows_and_trace_storage_are_charged_until_actual_release() {
    let invalid = [LINE, Support { kind: u32::MAX, ..LINE }];
    let required = COST + TRACE_EXTRA + (2 * size_of::<Support>() + 3 * size_of::<RoundSupport>()) as u64;
    for (short, expected) in [(1, BUDGET), (0, ARGUMENT)] {
        let mut context = Opened::new();
        context.with(|live| live.leave_test_budget(required - short));
        let mut out = 9;
        assert_eq!(trace(&mut context, &invalid, &mut out), expected);
        assert_eq!(out, 9);
    }

    let mut context = Opened::new();
    let baseline = context.with(|live| live.outer(0, 0).unwrap());
    let rows = [LINE, Support { start: Point { x: 4, y: 0 }, end: Point { x: 14, y: 0 }, ..LINE }];
    let mut report = 0;
    assert_eq!(trace(&mut context, &rows, &mut report), OK);
    let (ranges,bytes) = context.with(|context| {
        let ranges = context.get(report).unwrap().storage().unwrap().ranges;
        let bytes = ranges.map(|range| range_size(range).unwrap());
        assert!(bytes[..4].iter().sum::<u64>() > 0 && bytes[4..6].iter().sum::<u64>() > 0);
        assert!(bytes[6..].iter().sum::<u64>() > 0);
        assert_eq!(context.outer(0, 0).unwrap(), baseline + bytes.iter().sum::<u64>());
        (ranges,bytes)
    });

    let mut ids = vec![45u32; MAX_GRID_BATCH + 1];
    // Safety：缓冲实际容纳所有声明项且与本线程的活上下文不相交。仅逻辑上超出批读上限。
    let status = unsafe { cosmos_v1_round_boolean_sources(
        context.raw(), report, 0, 0, 0, 0, ids.len() as u32, ids.as_mut_ptr(),
    ) };
    assert_eq!(status, LIMIT);
    assert!(ids.iter().all(|&id| id == 45));
    let mut area = 0;
    // Safety：独占本线程的活上下文，单项可写输出与之分离。
    let status = unsafe { cosmos_v1_take_round_region(context.raw(), report, &mut area) };
    assert_eq!(status, OK);
    context.with(|context| {
        assert_eq!(context.get(area).unwrap().storage().unwrap().ranges[..4], ranges[..4]);
        assert_eq!(context.outer(0, 0).unwrap(), baseline + bytes[..4].iter().sum::<u64>());
        context.release(area).unwrap();
        assert_eq!(context.outer(0, 0).unwrap(), baseline);
    });
}

#[test]
fn failed_transfer_keeps_the_boolean_report() {
    let mut context = Opened::new();
    let mut h = 0;
    assert_eq!(trace(&mut context, &[LINE; 2], &mut h), OK);
    context.with(|live| live.leave_test_budget(0));
    let mut out = 318;
    // Safety：同一创建线程串行借用存活上下文，输出有效、独占且分离。
    let status = unsafe { cosmos_v1_take_round_region(context.raw(), h, &mut out) };
    assert_eq!(status, BUDGET);
    assert_eq!(out, 318);
    context.with(|context| {
        assert!(matches!(context.get(h), Ok(crate::object::Object::RoundBooleanTrace(_))));
        context.release(h).unwrap();
    });
}
