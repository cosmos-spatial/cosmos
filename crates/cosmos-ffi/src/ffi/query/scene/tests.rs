use super::*;
use crate::{ffi::test_context::Opened, status::{BUDGET, HANDLE}};
use cosmos_api::{CancellationState, ErrorCode, Region};

#[test]
fn transfer_state_once_and_keep_the_original_owners_after_refusal() {
    let state = CancellationState::new();
    let token = state.token();
    let bytes = token.borrowed_state_bytes() as u64;
    assert_eq!(scene::query(&[], &[], 0, 0, token).err().unwrap().code, ErrorCode::InternalInvariantViolation);
    assert!(scene::query(&[], &[], 0, bytes, token).is_ok());
    let mut owner = Opened::new();
    owner.with(|ctx| {
        let base = ctx.outer(0, 0).unwrap();
        let region = Region::rectangle([0,0], [4,4]).unwrap();
        let h = ctx.publish_work(Object::Region(region), 0).unwrap();
        let items = [Item { id: 4, material: h }, Item { id: 7, material: h }];
        let rules = [Rule { left: 1, right: 0, kind: 1, limit_nm: 0, reserved: 0 }];
        let live = CONTROL + size_of_val(&items) as u64 + size_of_val(&rules) as u64;
        let report = build(ctx, &items, &rules, 0, live).unwrap();
        let handle = ctx.publish_work(report, live).unwrap();
        let Object::Scene(value) = ctx.get(handle).unwrap() else { panic!() };
        assert_eq!(value.pair(0).unwrap().conflicts, [0]);
        assert_eq!(scene::witness(value, 0, false, 0, token).err().unwrap().code, ErrorCode::InternalInvariantViolation);
        assert!(scene::witness(value, 0, false, bytes, token).unwrap().is_some());
        let wrong = [Item { id: 5, material: handle }];
        assert_eq!(build(ctx, &wrong, &rules, 0, live).err(), Some(HANDLE));
        ctx.release(handle).unwrap();
        ctx.release(h).unwrap();
        assert_eq!(ctx.outer(0, 0).unwrap(), base);
    });
    owner.with(|ctx| {
        let region = Region::rectangle([0,0], [4,4]).unwrap();
        let h = ctx.publish_work(Object::Region(region), 0).unwrap();
        let items = [Item { id: 1, material: h }];
        ctx.leave_test_budget(CONTROL + size_of_val(&items) as u64);
        let before = ctx.outer(0,0).unwrap();
        let result = build(ctx, &items, &[], 0, CONTROL + size_of_val(&items) as u64);
        assert_eq!(result.err(), Some(BUDGET));
        assert_eq!(ctx.outer(0,0).unwrap(), before);
        assert!(ctx.get(h).is_ok());
        ctx.release(h).unwrap();
    });
}
