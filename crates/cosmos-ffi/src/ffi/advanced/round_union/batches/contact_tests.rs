use crate::ffi::test_context::Opened;
use super::super::POINT;
use super::{CONTACT_EXTRA, COST, Handle, RoundSupport, Support, cosmos_v1_trace_round_intersection};
use crate::{
    abi::{Point, SEGMENT}, allocations::range_size, object::Object,
    ffi::advanced::round_trace::{cosmos_v1_round_contact_sources, cosmos_v1_take_round_intersection},
    status::{ARGUMENT, BUDGET, LIMIT, OK},
};
use std::mem::size_of;

const LINE: Support = Support {
    start: Point { x: 0, y: 0 }, end: Point { x: 10, y: 0 }, center: Point { x: 0, y: 0 },
    kind: SEGMENT, diameter_nm: 4,
};
const TOP: Support = Support { start: Point { x: 0, y: 4 }, end: Point { x: 10, y: 4 }, ..LINE };
const PAD: Support = Support {
    start: Point { x: 30, y: 0 }, kind: POINT, ..LINE
};

fn trace(context: &mut Opened, a: &[Support], b: &[Support], out: &mut Handle) -> u32 {
    let (n, m) = (u32::try_from(a.len()).unwrap(), u32::try_from(b.len()).unwrap());
    // Safety：本线程独占存活上下文，两个可重叠切片完整初始化、只读。
    // 输出独占且与所有借用分离，调用期间均有效。
    unsafe { cosmos_v1_trace_round_intersection(
        context.raw(), a.as_ptr(), n, b.as_ptr(), m, out,
    ) }
}

fn take(context: &mut Opened, h: Handle, out: &mut Handle) -> u32 {
    // Safety：在创建线程串行借用存活上下文，单项输出有效、可写且分离。
    unsafe { cosmos_v1_take_round_intersection(context.raw(), h, out) }
}

#[test]
fn only_the_private_directory_retires_when_all_three_parts_move() {
    let mut context = Opened::new();
    let base = context.with(|live| live.outer(0, 0).unwrap());
    let disk = Support { start: Point { x: 60, y: 0 }, ..PAD };
    let other = Support { start: Point { x: 34, y: 0 }, ..PAD };
    let mut h = 0;
    assert_eq!(trace(&mut context, &[LINE, PAD, disk], &[TOP, other, disk], &mut h), OK);
    let (storage,geometry) = context.with(|context| {
        let storage = context.get(h).unwrap().storage().unwrap();
        let bytes = storage.ranges.map(|r| range_size(r).unwrap());
        let geometry = bytes.iter().sum::<u64>();
        assert!(bytes[..4].iter().sum::<u64>() > 0 && bytes[4..6].iter().sum::<u64>() > 0);
        assert!(bytes[6..].iter().sum::<u64>() > 0 && storage.exclusive > 0);
        assert_eq!(context.outer(0, 0).unwrap(), base + geometry + storage.exclusive);
        (storage,geometry)
    });
    let mut intersection = 0;
    assert_eq!(take(&mut context, h, &mut intersection), OK);
    context.with(|context| {
        assert!(context.get(h).is_err());
        assert_eq!(context.outer(0, 0).unwrap(), base + geometry);
        let retained = context.get(intersection).unwrap().storage().unwrap();
        assert_eq!(retained.exclusive, 0);
        for r in storage.ranges {
            if r[0] != r[1] { assert!(retained.ranges.contains(&r)); }
        }
        let handles = context.take_parts(intersection, 0).unwrap();
        assert_eq!(context.outer(0, 0).unwrap(), base + geometry);
        for part in handles { context.release(part).unwrap(); }
        assert_eq!(context.outer(0, 0).unwrap(), base);
    });
    assert_eq!(trace(&mut context, &[PAD], &[PAD], &mut h), OK);
    context.with(|context| {
        assert_eq!(context.get(h).unwrap().storage().unwrap().exclusive, 0);
        context.release(h).unwrap();
        assert_eq!(context.outer(0, 0).unwrap(), base);
    });
}

#[test]
fn limits_and_failed_contact_handoff_preserve_the_report_and_outputs() {
    let required = COST + CONTACT_EXTRA + (size_of::<Support>() + 2 * size_of::<RoundSupport>()) as u64;
    let invalid = [Support { kind: u32::MAX, ..LINE }];
    for (short, expected) in [(1, BUDGET), (0, ARGUMENT)] {
        let mut context = Opened::new();
        context.with(|live| live.leave_test_budget(required - short));
        let mut out = 964;
        assert_eq!(trace(&mut context, &invalid, &invalid, &mut out), expected);
        assert_eq!(out, 964);
    }

    let mut context = Opened::new();
    let mut h = 0;
    assert_eq!(trace(&mut context, &[LINE], &[TOP], &mut h), OK);
    let mut ids = vec![11u32; crate::abi::MAX_GRID_BATCH + 1];
    // Safety：超出的是逻辑批读上限，缓冲实际足够且和活上下文互斥。
    let status = unsafe { cosmos_v1_round_contact_sources(
        context.raw(), h, 1, 0, 0, 0, ids.len() as u32, ids.as_mut_ptr(),
    ) };
    assert_eq!(status, LIMIT);
    assert!(ids.iter().all(|&id| id == 11));
    context.with(|live| live.leave_test_budget(0));
    let mut out = 93;
    assert_eq!(take(&mut context, h, &mut out), BUDGET);
    assert_eq!(out, 93);
    context.with(|context| {
        assert!(matches!(context.get(h), Ok(Object::RoundIntersectionTrace(_))));
        context.release(h).unwrap();
    });
}
