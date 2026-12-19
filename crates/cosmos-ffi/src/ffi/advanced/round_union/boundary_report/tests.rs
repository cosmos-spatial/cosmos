use crate::ffi::test_context::Opened;
use super::*;
use super::super::{Point, POINT, live_bytes};
use crate::{
    allocations::range_size, context::WORKING_LIMIT, status::{ARGUMENT, BUDGET, OK},
};
use cosmos_api::{CancellationState, ErrorCode, Region, union_round_supports};

const PAD: Support = Support {
    start: Point { x: 4, y: 4 }, end: Point { x: 0, y: 0 }, center: Point { x: 0, y: 0 },
    kind: POINT, diameter_nm: 8,
};

fn submit(context: &mut Opened, target: Handle, input: &[Support], out: &mut Handle) -> Status {
    let n = u32::try_from(input.len()).unwrap();
    // Safety：单线程串行独占上下文。数组和句柄各自完整有效，与彼此和上下文分离。
    unsafe {
        cosmos_v1_trace_round_boundary(
            context.raw(), target, input.as_ptr(), n, 1, out,
        )
    }
}

#[test]
fn only_present_tables_remain_charged_and_readable_after_releasing_the_target() {
    let mut c = Opened::new();
    let base = c.with(|live| live.outer(0,0).unwrap());
    for (empty,n,active) in [
        (false,2,[true,true,true,true]), (false,0,[true,false,false,false]),
        (true,2,[false,false,true,false]), (true,0,[false;4]),
    ] {
        let value = if empty {
            Object::AlgebraicRegion(union_round_supports(&[]).unwrap())
        } else {
            Object::Region(Region::rectangle([0,0],[8,8]).unwrap())
        };
        let target = c.with(|live| live.publish_work(value,0).unwrap());
        let mut handle = 0;
        assert_eq!(submit(&mut c,target,&[PAD;2][..n],&mut handle),OK);
        c.with(|c| {
            c.release(target).unwrap();
            let object = c.get(handle).unwrap();
            let storage = object.storage().unwrap();
            assert_eq!(storage.exclusive,0);
            let mut bytes = 0;
            for (i,range) in storage.ranges.into_iter().enumerate() {
                let size = range_size(range).unwrap();
                assert_eq!(size != 0,active[i/2]);
                bytes += size;
            }
            assert_eq!(c.outer(0,0).unwrap(),base+bytes);
            let Object::RoundBoundary(r) = object else { panic!() };
            assert_eq!(r.len(),n);
            if n != 0 { assert_eq!(r.hit_count(1),Some(if empty {0} else {4})); }
            c.release(handle).unwrap();
            assert_eq!(c.outer(0,0).unwrap(),base);
        });
    }
}

#[test]
fn conversion_and_the_resident_cancel_state_are_admitted_before_publication() {
    let invalid = Support { kind: u32::MAX, ..PAD };
    let exact = live_bytes(2).unwrap() + EXTRA + 2 * size_of::<RoundSupport>() as u64;
    for (short,expected) in [(1,BUDGET),(0,ARGUMENT)] {
        let mut c = Opened::new();
        let board = Region::rectangle([0,0],[8,8]).unwrap();
        let (target,before) = c.with(|c| {
            let target = c.publish_work(Object::Region(board),0).unwrap();
            c.leave_test_budget(exact-short);
            let before = c.outer(0,0).unwrap();
            (target,before)
        });
        let mut out = 87;
        assert_eq!(submit(&mut c,target,&[PAD,invalid],&mut out),expected);
        assert_eq!(submit(&mut c,target,&[PAD;2],&mut out),BUDGET);
        assert_eq!(out,87);
        c.with(|c| {
            assert_eq!(c.outer(0,0).unwrap(),before);
            c.release(target).unwrap();
        });
    }
    let board = Region::rectangle([0,0],[8,8]).unwrap();
    let state = CancellationState::new();
    let token = state.token();
    let row = decode(PAD).unwrap();
    let run = |n| bridge::trace_round_boundary((&board).into(), &[row], 1, n, token);
    assert_eq!(run(0).err().unwrap().code, ErrorCode::InternalInvariantViolation);
    assert_eq!(run(token.borrowed_state_bytes() as u64).unwrap().hit_count(0),Some(4));
    assert_eq!(run(WORKING_LIMIT).err().unwrap().code, ErrorCode::BudgetExceeded);
    state.request_cancel();
    assert_eq!(run(WORKING_LIMIT).err().unwrap().code, ErrorCode::Cancelled);
}
