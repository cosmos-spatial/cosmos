use crate::ffi::test_context::Opened;
use super::*;
use super::super::{POINT, Point};
use crate::{context::WORKING_LIMIT, status::{ARGUMENT, BUDGET, OK}};
use cosmos_api::{CancellationState, ErrorCode, Region};

const PAD: Support = Support {
    start: Point { x: 5, y: 5 }, end: Point { x: 0, y: 0 }, center: Point { x: 0, y: 0 },
    kind: POINT, diameter_nm: 3,
};
const SAVED: Gap = Gap { placement: 99, gap_kind: 98, lower_nm: 97 };

fn submit(context: &mut Opened, region: Handle, input: &[Support], out: &mut [Gap]) -> Status {
    assert_eq!(input.len(), out.len());
    let count = u32::try_from(input.len()).unwrap();
    // Safety：创建线程独占有效上下文，完整等长数组分别只读与可写且互不重叠。
    unsafe {
        cosmos_v1_round_boundary_gaps(
            context.raw(), region, input.as_ptr(), count, 4, out.as_mut_ptr(),
        )
    }
}

#[test]
fn both_buffers_are_admitted_before_conversion_and_an_error_keeps_the_full_output() {
    let invalid = [PAD, Support { kind: u32::MAX, ..PAD }];
    let exact = COST + 2 * (size_of::<Support>() + size_of::<RoundSupport>() + 2*size_of::<Gap>()) as u64;
    for (short, expected) in [(1,BUDGET), (0,ARGUMENT)] {
        let mut c = Opened::new();
        let target = Region::rectangle([0,0],[10,10]).unwrap();
        let (region,live) = c.with(|c| {
            let region = c.publish_work(Object::Region(target),0).unwrap();
            c.leave_test_budget(exact - short);
            let live = c.outer(0,0).unwrap();
            (region,live)
        });
        let mut out = [SAVED; 2];
        assert_eq!(submit(&mut c,region,&invalid,&mut out),expected);
        assert_eq!(submit(&mut c,region,&[PAD;2],&mut out),BUDGET);
        assert_eq!(out,[SAVED;2]);
        c.with(|c| {
            assert_eq!(c.outer(0,0).unwrap(),live);
            c.release(region).unwrap();
        });
    }
}

#[test]
fn the_batch_creates_no_slot_and_both_kernel_phases_cover_the_same_cancel_state() {
    let mut c = Opened::new();
    let base = c.with(|live| live.outer(0,0).unwrap());
    let target = Region::rectangle([0,0],[10,10]).unwrap();
    let (h,original) = c.with(|c| {
        let h = c.publish_work(Object::Region(target),0).unwrap();
        let original = c.outer(0,0).unwrap();
        (h,original)
    });
    let mut out = [SAVED;2];
    assert_eq!(submit(&mut c,h,&[PAD;2],&mut out),OK);
    assert_eq!(out,[Gap { placement:1, gap_kind:2, lower_nm:3 };2]);
    c.with(|c| {
        assert_eq!(c.outer(0,0).unwrap(),original);
        {
            let state = CancellationState::new();
            let token = state.token();
            let bytes = token.borrowed_state_bytes() as u64;
            let region = c.get(h).unwrap().region_ref().unwrap();
            let open = |n| bridge::boundary_connectivity(region,n,token);
            assert_eq!(open(0).err().unwrap().code,ErrorCode::InternalInvariantViolation);
            assert_eq!(open(WORKING_LIMIT).err().unwrap().code,ErrorCode::BudgetExceeded);
            let index = open(bytes).unwrap();
            let supports = [decode(PAD).unwrap()];
            let read = |n| bridge::round_boundary_gaps(&index,&supports,4,n,token);
            assert_eq!(read(0).err().unwrap().code,ErrorCode::InternalInvariantViolation);
            assert_eq!(read(WORKING_LIMIT).err().unwrap().code,ErrorCode::BudgetExceeded);
            let r = read(bytes).unwrap();
            assert_eq!(r.get(0),Some(BoundaryGap::BetweenNm { lower_nm:3 }));
            assert_eq!(r.placements().get(0),Some(RoundSupportPlacement::StrictlyInside));
            drop(r);
            state.request_cancel();
            assert_eq!(read(WORKING_LIMIT).err().unwrap().code,ErrorCode::Cancelled);
            assert_eq!(open(WORKING_LIMIT).err().unwrap().code,ErrorCode::Cancelled);
        }
        c.release(h).unwrap();
        assert_eq!(c.outer(0,0).unwrap(),base);
    });
}
