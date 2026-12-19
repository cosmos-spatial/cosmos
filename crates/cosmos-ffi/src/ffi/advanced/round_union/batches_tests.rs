use crate::ffi::test_context::Opened;
use super::{COST, Handle, Operation, RoundSupport, Support, bridge, cosmos_v1_round_boolean,
    cosmos_v1_round_intersection_all};
use crate::{abi::Point, context::WORKING_LIMIT, status::{ARGUMENT, BUDGET, OK}};
use cosmos_api::{CancellationState, ErrorCode};
use std::mem::size_of;

const ZERO: Point = Point { x: 0, y: 0 };
const PAD: Support = Support {
    start: ZERO, end: ZERO, center: ZERO, kind: super::super::POINT, diameter_nm: 3,
};

fn call(context: &mut Opened, rows: &[Support; 3], regular: bool, out: &mut Handle) -> u32 {
    let p = context.raw();
    let (a, b) = (rows.as_ptr(), rows[1..].as_ptr());
    // Safety：活上下文在创建线程独占，两个只读数组在同一分配中共享中间行，
    // 均初始化且各有两项。输出独占，和上述存储分离，所有借用有效至返回。
    unsafe {
        if regular {
            cosmos_v1_round_boolean(p, 1, a, 2, b, 2, out)
        } else {
            cosmos_v1_round_intersection_all(p, a, 2, b, 2, out)
        }
    }
}

#[test]
fn shared_input_needs_three_raw_rows_but_four_converted_rows() {
    let required = COST + (3 * size_of::<Support>() + 4 * size_of::<RoundSupport>()) as u64;
    let invalid = [PAD, PAD, Support { kind: u32::MAX, diameter_nm: 0, ..PAD }];
    for regular in [true, false] {
        for (short, expected) in [(1, BUDGET), (0, ARGUMENT)] {
            let mut context = Opened::new();
            let before = context.with(|context| {
                context.leave_test_budget(required - short);
                let before = context.outer(0, 0).unwrap();
                before
            });
            let mut out = 371;
            assert_eq!(call(&mut context, &invalid, regular, &mut out), expected);
            assert_eq!(call(&mut context, &[PAD; 3], regular, &mut out), BUDGET);
            assert_eq!(out, 371);
            context.with(|live| assert_eq!(live.outer(0, 0).unwrap(), before));
        }
    }
}

#[test]
fn batch_result_releases_and_cancellation_state_is_handed_over_once() {
    let mut context = Opened::new();
    let before = context.with(|live| live.outer(0, 0).unwrap());
    for regular in [true, false] {
        let mut out = 0;
        assert_eq!(call(&mut context, &[PAD; 3], regular, &mut out), OK);
        context.with(|context| {
            assert!(context.outer(0, 0).unwrap() > before);
            context.release(out).unwrap();
            assert_eq!(context.outer(0, 0).unwrap(), before);
        });
    }
    let state = CancellationState::new();
    let rows = [super::super::decode(PAD).unwrap()];
    let input = [&rows[..], &rows[..]];
    for (outer, code) in [(0, ErrorCode::InternalInvariantViolation), (WORKING_LIMIT, ErrorCode::BudgetExceeded)] {
        let regular = bridge::round_boolean(input, Operation::Union, outer, state.token()).err().unwrap();
        let common = bridge::round_intersection_all(input, outer, state.token()).err().unwrap();
        assert_eq!(regular.code, code);
        assert_eq!(common.code, code);
    }
}
