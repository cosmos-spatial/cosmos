use crate::ffi::test_context::Opened;
use super::{POINT, Point, RoundSupport, Support, bridge, cosmos_v1_round_union, live_bytes};
use crate::{context::WORKING_LIMIT, status::{ARGUMENT, BUDGET, OK}};
use cosmos_api::{CancellationState, ErrorCode};
use std::mem::size_of;

const PAD: Support = Support {
    start: Point { x: 4, y: 7 }, end: Point { x: 0, y: 0 }, center: Point { x: 0, y: 0 },
    kind: POINT, diameter_nm: 5,
};

fn call(context: &mut Opened, input: &[Support], out: &mut u64) -> u32 {
    let n = u32::try_from(input.len()).unwrap();
    // Safety：独占本线程创建的存活上下文。连续、已初始化的输入与单个可写句柄
    // 分离且存活到同步返回，错误编码仅是整数字段值，不影响内存有效性。
    unsafe {
        cosmos_v1_round_union(context.raw(), input.as_ptr(), n, out)
    }
}

#[test]
fn complete_conversion_is_admitted_before_reading_and_failure_keeps_the_context() {
    let invalid = [Support { kind: u32::MAX, ..PAD }, PAD];
    let required = live_bytes(2).unwrap() + 2 * size_of::<RoundSupport>() as u64;
    for (short, expected) in [(1, BUDGET), (0, ARGUMENT)] {
        let mut context = Opened::new();
        let before = context.with(|context| {
            context.leave_test_budget(required - short);
            let before = context.outer(0, 0).unwrap();
            before
        });
        let mut out = 981;
        assert_eq!(call(&mut context, &invalid, &mut out), expected);
        assert_eq!(out, 981);
        assert_eq!(call(&mut context, &[PAD, PAD], &mut out), BUDGET);
        assert_eq!(out, 981);
        context.with(|live| assert_eq!(live.outer(0, 0).unwrap(), before));
    }
}

#[test]
fn release_restores_all_resident_bytes_and_the_kernel_charges_its_own_token() {
    let mut context = Opened::new();
    let base = context.with(|live| live.outer(0, 0).unwrap());
    let mut out = 0;
    assert_eq!(call(&mut context, &[PAD], &mut out), OK);
    context.with(|context| {
        assert!(context.outer(0, 0).unwrap() > base);
        context.release(out).unwrap();
        assert_eq!(context.outer(0, 0).unwrap(), base);
    });
    let stop = CancellationState::new();
    let row = super::decode(PAD).unwrap();
    let error = bridge::round_union(&[row], 0, stop.token()).err().unwrap();
    assert_eq!(error.code, ErrorCode::InternalInvariantViolation);
    let error = bridge::round_union(&[row], WORKING_LIMIT, stop.token()).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    stop.request_cancel();
    let error = bridge::round_union(&[row], WORKING_LIMIT, stop.token()).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
}
