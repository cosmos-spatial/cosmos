use crate::ffi::test_context::Opened;
use super::{CONTROL, Handle, MixedRegionInstruction, Step, cosmos_v1_mixed_region_chain};
use super::trace::{cosmos_v1_take_mixed_region, cosmos_v1_trace_mixed_region_chain};
use crate::{
    context::{Context, WORKING_LIMIT},
    object::Object,
    status::{ARGUMENT, BUDGET, HANDLE, OK, Status},
};
use cosmos_api::{AlgebraicRegion, CancellationState, ErrorCode, Region, bridge};
use std::mem::size_of;

fn submit(context: &mut Opened, seed: Handle, rows: &[Step], out: &mut Handle) -> Status {
    let count = u32::try_from(rows.len()).unwrap();
    // Safety：本线程独占上下文，单一只读指令切片和一个有效输出在调用期内互斥。
    unsafe { cosmos_v1_mixed_region_chain(
        context.raw(), seed, rows.as_ptr(), count, out,
    ) }
}

fn offset(context: &mut Context, h: Handle, radius: u32) -> Handle {
    let source = context.get(h).unwrap();
    let Object::Region(region) = source else { panic!() };
    let outer = context.outer(source.borrowed(None).unwrap(), 0).unwrap();
    let wider = bridge::offset(region, radius, outer, context.cancel()).unwrap();
    context.publish_work(Object::AlgebraicRegion(wider), 0).unwrap()
}

#[test]
fn shared_offsets_and_repeated_positions_transfer_the_physical_union_once() {
    let mut context = Opened::new();
    let (base,seed,first,second) = context.with(|context| {
        let base = context.outer(0, 0).unwrap();
        let material = Region::rectangle([0, 0], [20, 10]).unwrap();
        let seed = context.publish_work(Object::Region(material), 0).unwrap();
        let first = offset(context, seed, 2);
        let second = offset(context, seed, 3);
        let handles = [seed, first, second, first, seed];
        let resident = context.outer(0, 0).unwrap();
        let inline = (size_of::<Region>() + 2 * size_of::<AlgebraicRegion>()) as u64;
        assert_eq!(context.region_batch_outer::<true>(handles.into_iter(), 0),
            Ok((resident, resident - base + inline)));
        assert_eq!(context.region_batch_outer::<false>(handles.into_iter(), 0), Err(HANDLE));
        (base,seed,first,second)
    });
    let rows = [
        Step { operand: first, operation: 0, reserved: 0 },
        Step { operand: second, operation: 1, reserved: 0 },
        Step { operand: first, operation: 2, reserved: 0 },
        Step { operand: seed, operation: 0, reserved: 0 },
    ];
    let mut out = 0;
    assert_eq!(submit(&mut context, seed, &rows, &mut out), OK);
    context.with(|context| {
        for h in [first, seed, second] { context.release(h).unwrap(); }
        assert!(matches!(context.get(out), Ok(Object::AlgebraicRegion(_))));
        context.release(out).unwrap();
        assert_eq!(context.outer(0, 0).unwrap(), base);
    });
}

#[test]
fn raw_and_converted_rows_are_admitted_before_the_first_instruction() {
    let required = CONTROL + (size_of::<Step>() + size_of::<MixedRegionInstruction<'_>>()) as u64;
    for (short, expected) in [(1, BUDGET), (0, ARGUMENT)] {
        let mut context = Opened::new();
        let material = Region::rectangle([0, 0], [20, 10]).unwrap();
        let (seed,bad) = context.with(|context| {
            let seed = context.publish_work(Object::Region(material), 0).unwrap();
            let bad = Step { operand: seed, operation: 4, reserved: 0 };
            context.leave_test_budget(required - short);
            (seed,bad)
        });
        let mut out = 89;
        assert_eq!(submit(&mut context, seed, &[bad], &mut out), expected);
        assert_eq!(out, 89);
        context.with(|live| live.release(seed).unwrap());
    }
}

#[test]
fn only_a_resident_cancel_state_can_move_into_mixed_admission() {
    let seed = Region::rectangle([0, 0], [20, 10]).unwrap();
    let source = CancellationState::new();
    let token = source.token();
    let run = |outer| bridge::mixed_region_chain((&seed).into(), &[], outer, token);
    assert_eq!(run(0).err().unwrap().code, ErrorCode::InternalInvariantViolation);
    assert!(run(token.borrowed_state_bytes() as u64).is_ok());
    assert_eq!(run(WORKING_LIMIT).err().unwrap().code, ErrorCode::BudgetExceeded);
    source.request_cancel();
    assert_eq!(run(WORKING_LIMIT).err().unwrap().code, ErrorCode::Cancelled);
}

fn report(context: &mut Opened, seed: Handle, rows: &[Step], out: &mut Handle) -> Status {
    let count = u32::try_from(rows.len()).unwrap();
    // Safety：创建线程独占存活上下文，输入切片与输出互斥，均保持至同步返回。
    unsafe { cosmos_v1_trace_mixed_region_chain(
        context.raw(), seed, rows.as_ptr(), count, out,
    ) }
}

fn take(context: &mut Opened, h: Handle, out: &mut Handle) -> Status {
    // Safety：本线程独占活上下文，单个输出独占、有效且与之分离。
    unsafe { cosmos_v1_take_mixed_region(context.raw(), h, out) }
}

#[test]
fn transfer_retires_only_the_chain_directory_and_its_internal_knots() {
    let mut context = Opened::new();
    let (baseline,a,b) = context.with(|context| {
        let baseline = context.outer(0, 0).unwrap();
        let mut plate = |x| {
            let region = Region::rectangle([x, 0], [x + 8, 6]).unwrap();
            context.publish_work(Object::Region(region), 0).unwrap()
        };
        let (a, b) = (plate(0), plate(4));
        (baseline,a,b)
    });
    let rows = [Step { operand: b, operation: 0, reserved: 0 }];
    let mut h = 0;
    assert_eq!(report(&mut context, a, &rows, &mut h), OK);
    let (ranges,bytes) = context.with(|context| {
        context.release(a).unwrap();
        context.release(b).unwrap();
        let ranges = context.get(h).unwrap().storage().unwrap().ranges;
        let bytes = ranges.map(|r| crate::allocations::range_size(r).unwrap());
        for group in [&bytes[..4], &bytes[4..6], &bytes[6..]] {
            assert!(group.iter().sum::<u64>() > 0);
        }
        assert_eq!(context.outer(0, 0).unwrap(), baseline + bytes.iter().sum::<u64>());
        (ranges,bytes)
    });
    let mut area = 0;
    assert_eq!(take(&mut context, h, &mut area), OK);
    context.with(|context| {
        assert_eq!(context.get(area).unwrap().storage().unwrap().ranges[..4], ranges[..4]);
        assert_eq!(context.outer(0, 0).unwrap(), baseline + bytes[..4].iter().sum::<u64>());
        context.release(area).unwrap();
        assert_eq!(context.outer(0, 0).unwrap(), baseline);
    });
}

#[test]
fn trace_budget_failure_retains_the_report_and_does_not_write_the_output() {
    let mut context = Opened::new();
    let region = Region::rectangle([0, 0], [20, 10]).unwrap();
    let source = CancellationState::new();
    let token = source.token();
    let run = |outer| bridge::trace_mixed_region_chain((&region).into(), &[], outer, token);
    assert_eq!(run(0).err().unwrap().code, ErrorCode::InternalInvariantViolation);
    assert!(run(token.borrowed_state_bytes() as u64).is_ok());
    assert_eq!(run(WORKING_LIMIT).err().unwrap().code, ErrorCode::BudgetExceeded);
    let seed = context.with(|live| live.publish_work(Object::Region(region), 0).unwrap());
    let mut h = 0;
    assert_eq!(report(&mut context, seed, &[], &mut h), OK);
    context.with(|live| live.leave_test_budget(0));
    let mut out = 57;
    assert_eq!(take(&mut context, h, &mut out), BUDGET);
    assert_eq!(report(&mut context, seed, &[], &mut out), BUDGET);
    context.with(|context| {
        assert!(matches!(context.get(h), Ok(Object::MixedChainTrace(_))));
        assert_eq!(out, 57);
        context.release(h).unwrap();
        context.release(seed).unwrap();
    });
}
