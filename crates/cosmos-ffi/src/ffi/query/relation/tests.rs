use crate::ffi::test_context::Opened;
use super::{Handle, Object, RegionMatrix, bridge, cosmos_v1_intersection_dimension, cosmos_v1_relate_regions};
use crate::{context::{Context, WORKING_LIMIT}, status::{BUDGET, OK, Status}};
use cosmos_api::{AlgebraicRegion, CancellationState, ErrorCode, Region};
use std::mem::size_of;

fn submit(context: &mut Opened, a: Handle, b: Handle, out: &mut RegionMatrix) -> Status {
    // Safety：在创建线程独占使用活上下文，输出记录完整可写且与之分离。
    unsafe { cosmos_v1_relate_regions(context.raw(), a, b, out) }
}

fn dimension(context: &mut Opened, a: Handle, b: Handle, out: &mut i32) -> Status {
    // Safety：本线程串行独占上下文与有效单项输出，两者分离至返回。
    unsafe { cosmos_v1_intersection_dimension(context.raw(), a, b, out) }
}

fn prepare(context: &mut Context, seed: Handle, radius: u32) -> Handle {
    let obj = context.get(seed).unwrap();
    let Object::Region(region) = obj else { panic!() };
    let outer = context.outer(obj.borrowed(None).unwrap(), 0).unwrap();
    let grown = bridge::offset(region, radius, outer, context.cancel()).unwrap();
    context.publish_work(Object::AlgebraicRegion(grown), 0).unwrap()
}

#[test]
fn identical_and_related_owners_are_transferred_once_without_a_result_slot() {
    let mut context = Opened::new();
    let (seed,first,second,resident) = context.with(|context| {
        let base = context.outer(0, 0).unwrap();
        let value = Region::rectangle([0, 0], [10, 10]).unwrap();
        let seed = context.publish_work(Object::Region(value), 0).unwrap();
        let first = prepare(context, seed, 2);
        let inline = size_of::<AlgebraicRegion>() as u64;
        let pair = context.outer(0, 0).unwrap();
        let original = context.get(seed).unwrap();
        let object = context.get(first).unwrap();
        let physical = pair - base + inline + size_of::<Region>() as u64;
        assert_eq!(original.borrowed(Some(object)).unwrap(), physical);
        assert_eq!(object.borrowed(Some(original)).unwrap(), physical);
        assert_eq!(object.borrowed(Some(object)), object.borrowed(None));

        let second = prepare(context, seed, 3);
        let resident = context.outer(0, 0).unwrap();
        let a = context.get(first).unwrap();
        let b = context.get(second).unwrap();
        assert_eq!(a.borrowed(Some(b)).unwrap(), resident - base + 2 * inline);
        (seed,first,second,resident)
    });
    let mut out = RegionMatrix {
        cells: [[86; 3]; 3], intersection_dimension: 86, intersects: 86, touches: 86, covers: 86,
        covered_by: 86, contains_in_interior: 86, same_set: 86, overlaps: 86,
    };
    assert_eq!(submit(&mut context, second, first, &mut out), OK);
    assert_eq!(out.cells, [[2, 1, 2], [-1, -1, 1], [-1, -1, 2]]);
    assert_eq!(out.contains_in_interior, 1);
    context.with(|context| {
        assert_eq!(context.outer(0, 0).unwrap(), resident);
        context.release(seed).unwrap();
    });
    assert_eq!(submit(&mut context, first, first, &mut out), OK);
    assert_eq!(out.same_set, 1);
    let saved = out.cells;
    let point = cosmos_api::Point::try_from_i32(cosmos_api::RawPoint32::new(0, 0)).unwrap();
    let wrong = context.with(|context| {
        let wrong = context.publish_work(Object::Point(point), 0).unwrap();
        context.leave_test_budget(0);
        wrong
    });
    assert_eq!(submit(&mut context, first, second, &mut out), BUDGET);
    assert_eq!(out.cells, saved);
    assert_eq!(out.same_set, 1);
    let mut dimension_out = 86;
    assert_eq!(dimension(&mut context, first, second, &mut dimension_out), BUDGET);
    // 无预算时仍先判定错类，避免将无效句柄掩盖为正常计算的资源失败。
    assert_eq!(dimension(&mut context, first, wrong, &mut dimension_out), crate::status::HANDLE);
    assert_eq!(submit(&mut context, wrong, first, &mut out), crate::status::HANDLE);
    assert_eq!(dimension_out, 86);
    assert_eq!(out.cells, saved);
    context.with(|context| {
        context.release(wrong).unwrap();
        context.release(first).unwrap();
        context.release(second).unwrap();
    });
}

#[test]
fn relation_requires_one_resident_cancel_state() {
    let region = Region::rectangle([0, 0], [20, 10]).unwrap();
    let source = CancellationState::new();
    let token = source.token();
    let run = |outer| bridge::relate_regions((&region).into(), (&region).into(), outer, token);
    assert_eq!(run(0).unwrap_err().code, ErrorCode::InternalInvariantViolation);
    assert!(run(token.borrowed_state_bytes() as u64).unwrap().same_set());
    assert_eq!(run(WORKING_LIMIT).unwrap_err().code, ErrorCode::BudgetExceeded);
    source.request_cancel();
    assert_eq!(run(WORKING_LIMIT).unwrap_err().code, ErrorCode::Cancelled);
}
