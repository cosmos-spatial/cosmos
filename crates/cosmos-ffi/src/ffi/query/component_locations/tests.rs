use crate::ffi::test_context::Opened;
use super::{
    Handle, Hit, MAX_GRID_BATCH, Object, Point, Status, bridge, cosmos_v1_locate_components,
    cosmos_v1_location_hits,
};
use super::super::location::cosmos_v1_locate_batch;
use crate::{allocations::range_size, context::WORKING_LIMIT, status::{BUDGET, LIMIT, OK}};
use cosmos_api::{CancellationState, ErrorCode, Region, union_round_supports};

fn submit(context: &mut Opened, seed: Handle, input: &[Point], out: &mut Handle) -> Status {
    // Safety：本线程独占存活上下文，完整点数组与独占输出均对齐且相互分离。
    unsafe {
        cosmos_v1_locate_components(
            context.raw(), seed, input.as_ptr(), u32::try_from(input.len()).unwrap(), out,
        )
    }
}

#[test]
fn only_the_physical_directory_and_point_table_survive_release() {
    let mut context = Opened::new();
    let base = context.with(|live| live.outer(0, 0).unwrap());
    let points = [Point { x: 0, y: 0 }; 2];
    for (empty, n, expected) in [(false,2,4), (false,0,2), (true,2,0), (true,0,0)] {
        let material = if empty {
            Object::AlgebraicRegion(union_round_supports(&[]).unwrap())
        } else {
            Object::Region(Region::rectangle([0,0], [6,8]).unwrap())
        };
        let seed = context.with(|live| live.publish_work(material, 0).unwrap());
        let mut handle = 0;
        assert_eq!(submit(&mut context, seed, &points[..n], &mut handle), OK);
        context.with(|context| {
            context.release(seed).unwrap();
            let value = context.get(handle).unwrap();
            let storage = value.storage().unwrap();
            assert_eq!(storage.exclusive, 0);
            let mut total = 0;
            for (i, range) in storage.ranges.into_iter().enumerate() {
                let bytes = range_size(range).unwrap();
                assert_eq!(bytes > 0, i < expected);
                total += bytes;
            }
            assert_eq!(context.outer(0,0).unwrap(), base + total);
            let Object::Locations(r) = value else { panic!() };
            assert_eq!(r.len(),n);
            assert_eq!(r.piece_count(), if empty { 0 } else { 4 });
            if n != 0 && !empty { assert!(matches!(r.get(0), Some(Hit::Boundary { pieces: [_,_], .. }))); }
            context.release(handle).unwrap();
            assert_eq!(context.outer(0,0).unwrap(), base);
        });
    }
}

#[test]
fn no_partial_statuses_or_handles_on_limit_or_budget_failure() {
    let mut context = Opened::new();
    let original = Region::rectangle([0,0], [6,8]).unwrap();
    let seed = context.with(|context| {
        let grown = bridge::offset(&original, 2, context.outer(0,0).unwrap(), context.cancel()).unwrap();
        let seed = context.publish_work(Object::AlgebraicRegion(grown), 0).unwrap();
        seed
    });
    let points = [Point { x: -2, y: 0 }; 2];
    let mut h = 0;
    assert_eq!(submit(&mut context, seed, &points, &mut h), OK);
    let mut ids = vec![7u32; MAX_GRID_BATCH+1];
    // Safety：实际提供声明长度的独占输出，与合法上下文和其内部存储分离。
    let rc = unsafe {
        cosmos_v1_location_hits(context.raw(), h, 0, 0, ids.len() as u32, ids.as_mut_ptr())
    };
    assert_eq!(rc, LIMIT);
    assert!(ids.iter().all(|&v| v == 7));
    context.with(|live| live.leave_test_budget(0));
    let mut out = 86;
    assert_eq!(submit(&mut context, seed, &points, &mut out), BUDGET);
    assert_eq!(out, 86);
    let mut values = [17,18];
    // Safety：本线程串行独占上下文。输入和输出为不相交、等长的两项数组。
    let rc = unsafe {
        cosmos_v1_locate_batch(context.raw(), seed, points.as_ptr(), 2, values.as_mut_ptr())
    };
    assert_eq!(rc, BUDGET);
    assert_eq!(values, [17,18]);
    context.with(|context| {
        context.release(h).unwrap();
        context.release(seed).unwrap();
    });
}

#[test]
fn both_phases_transfer_the_cancel_state_exactly_once() {
    let region = Region::rectangle([0,0], [6,8]).unwrap();
    let point = super::super::point(Point { x: 1, y: 1 }).unwrap();
    let state = CancellationState::new();
    let token = state.token();
    let run = |outer| bridge::locate_components((&region).into(), &[point], outer, token);
    assert_eq!(run(0).err().unwrap().code, ErrorCode::InternalInvariantViolation);
    assert_eq!(run(token.borrowed_state_bytes() as u64).unwrap().len(), 1);
    assert_eq!(run(WORKING_LIMIT).err().unwrap().code, ErrorCode::BudgetExceeded);
    state.request_cancel();
    assert_eq!(run(WORKING_LIMIT).err().unwrap().code, ErrorCode::Cancelled);
}
