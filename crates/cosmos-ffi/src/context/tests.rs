use super::{Context, WORKING_LIMIT};
use crate::{allocations::range_size, object::Object, status::{BUDGET, HANDLE}};
use cosmos_api::{ErrorCode, RawPoint32, bridge::{self, MaterialBooleanOperation, PointBatch}};

#[test]
fn cancellation_binding_and_publication_keep_peak_and_failure_order() {
    use crate::{cancellation::CancelOwner, status::CANCELLED};
    use std::ptr::NonNull;

    let mut context = Context::new(0).unwrap();
    let base = context.outer(0, 0).unwrap();
    let old = NonNull::new(CancelOwner::new().unwrap().into_raw()).unwrap();
    let fresh = NonNull::new(CancelOwner::new().unwrap().into_raw()).unwrap();
    // Safety：测试独占两个有效 C 引用及上下文，按调用约定归还。
    unsafe {
        context.set_cancel(Some(old), 0).unwrap();
        assert_eq!(context.outer(0, 0).unwrap(), base + CancelOwner::BYTES);
        old.as_ref().request();
        assert_eq!(context.set_cancel(Some(fresh), WORKING_LIMIT - base - CancelOwner::BYTES), Err(BUDGET));
        context.set_cancel(Some(old), WORKING_LIMIT).unwrap();
        drop(CancelOwner::from_raw(old));
        drop(CancelOwner::from_raw(fresh));
        assert_eq!(context.check_cancel(), Err(CANCELLED));
        let candidate = Object::Region(bridge::rectangle([0, 0], [1, 1], base, cosmos_api::CancellationToken::empty()).unwrap());
        let free = context.free;
        assert_eq!(context.publish_work(candidate, WORKING_LIMIT), Err(BUDGET));
        let candidate = Object::Point(cosmos_api::Point::try_from_i32(RawPoint32::new(0, 0)).unwrap());
        assert_eq!(context.publish_work(candidate, 0), Err(CANCELLED));
        assert_eq!(context.free, free);
        context.set_cancel(None, 0).unwrap();
    }
    assert_eq!(context.outer(0, 0).unwrap(), base);
    assert_eq!(context.check_cancel(), Ok(()));
}

#[test]
fn material_charges_shared_geometry_once_until_last_owner() {
    let mut context = Context::new(0).unwrap();
    let baseline = context.outer(0, 0).unwrap();
    for source_first in [true, false] {
        let region = bridge::rectangle([0, 0], [10, 10], baseline, cosmos_api::CancellationToken::empty()).unwrap();
        let source = context.publish_work(Object::Region(region), 0).unwrap();
        let object = context.get(source).unwrap();
        let Object::Region(region) = object else { unreachable!() };
        let source_bytes = object.borrowed(None).unwrap() - object.borrowed_inline();
        let outer = context.outer(object.borrowed(None).unwrap(), 0).unwrap();
        let first = bridge::offset(region, 2, outer, cosmos_api::CancellationToken::empty()).unwrap();
        let second = bridge::offset(region, 3, outer, cosmos_api::CancellationToken::empty()).unwrap();
        let [first_boundary, second_boundary] = [&first, &second].map(|offset| {
            let [a, b, c, d] = bridge::algebraic_region_ranges(offset).unwrap();
            assert_eq!(range_size(c).unwrap() + range_size(d).unwrap(), source_bytes);
            range_size(a).unwrap() + range_size(b).unwrap()
        });
        let first = context.publish_work(Object::AlgebraicRegion(first), 0).unwrap();
        let second = context.publish_work(Object::AlgebraicRegion(second), 0).unwrap();
        assert_eq!(context.outer(0, 0).unwrap(), baseline + source_bytes + first_boundary + second_boundary);
        let a = context.get(first).unwrap();
        let b = context.get(second).unwrap();
        let borrowed = a.borrowed(Some(b)).unwrap();
        assert_eq!(borrowed, a.borrowed_inline() + b.borrowed_inline() + source_bytes + first_boundary + second_boundary);
        assert_eq!(a.borrowed(Some(a)).unwrap(), a.borrowed(None).unwrap());
        if source_first {
            context.release(source).unwrap();
            assert_eq!(context.outer(0, 0).unwrap(), baseline + source_bytes + first_boundary + second_boundary);
            context.release(first).unwrap();
            assert_eq!(context.outer(0, 0).unwrap(), baseline + source_bytes + second_boundary);
            context.release(second).unwrap();
        } else {
            context.release(first).unwrap();
            assert_eq!(context.outer(0, 0).unwrap(), baseline + source_bytes + second_boundary);
            context.release(second).unwrap();
            assert_eq!(context.outer(0, 0).unwrap(), baseline + source_bytes);
            context.release(source).unwrap();
        }
        assert_eq!(context.outer(0, 0).unwrap(), baseline);
    }
}

#[test]
fn material_budget_rejects_before_slot_or_candidate_publication() {
    let mut context = Context::new(0).unwrap();
    let baseline = context.outer(0, 0).unwrap();
    let free = context.free;
    let candidate = Object::Region(bridge::rectangle([0, 0], [1, 1], baseline, cosmos_api::CancellationToken::empty()).unwrap());
    assert_eq!(context.publish_work(candidate, WORKING_LIMIT), Err(BUDGET));
    assert_eq!(context.free, free);
    assert_eq!(context.outer(0, 0).unwrap(), baseline);
    assert!(matches!(context.get(0), Err(HANDLE)));

    // 准备可容纳 50k 条借用，但正式峰值还需三列排序和候选。
    let input = vec![RawPoint32::new(0, 0); 50_000];
    assert_eq!(
        bridge::point_set(PointBatch::I32(&input), WORKING_LIMIT - 1_000_000, None).err().unwrap().code,
        ErrorCode::BudgetExceeded,
    );
    let input = (0..50_000).map(|index| RawPoint32::new(index, 0)).collect::<Vec<_>>();
    let a = bridge::point_set(PointBatch::I32(&input[..25_000]), 0, None).unwrap();
    let b = bridge::point_set(PointBatch::I32(&input[25_000..]), 0, None).unwrap();
    // 输入约 400k，结果约 400k。只给两阶段 600k，候选准入应拒绝。
    assert_eq!(
        bridge::point_boolean(&a, &b, MaterialBooleanOperation::Union, WORKING_LIMIT - 600_000, None)
            .err().unwrap().code,
        ErrorCode::BudgetExceeded,
    );
}

#[test]
fn material_network_retention_charges_support_once() {
    use cosmos_api::{DirectedContour, DirectedFragment, WireSet, bridge::ContourClosure};
    let mut context = Context::new(0).unwrap();
    let baseline = context.outer(0, 0).unwrap();
    for source_first in [true, false] {
        let wire = WireSet::from_directed_contours(&[DirectedContour {
            fragments: &[DirectedFragment::Segment { start: [0, 0], end: [1, 0] }],
            closure: ContourClosure::Open,
        }]).unwrap();
        let source = context.publish_work(Object::Wire(wire), 0).unwrap();
        let object = context.get(source).unwrap();
        let Object::Wire(wire) = object else { unreachable!() };
        let held = object.borrowed(None).unwrap() - object.borrowed_inline();
        let network = bridge::network(wire, context.outer(object.borrowed(None).unwrap(), 0).unwrap(), cosmos_api::CancellationToken::empty()).unwrap();
        let [a, b, c, d] = bridge::network_ranges(&network).unwrap();
        assert_eq!(range_size(a).unwrap() + range_size(b).unwrap(), held);
        let topology = range_size(c).unwrap() + range_size(d).unwrap();
        let net = context.publish_work(Object::Network(network), 0).unwrap();
        assert_eq!(context.outer(0, 0).unwrap(), baseline + held + topology);
        if source_first {
            context.release(source).unwrap();
            assert_eq!(context.outer(0, 0).unwrap(), baseline + held + topology);
            context.release(net).unwrap();
        } else {
            context.release(net).unwrap();
            assert_eq!(context.outer(0, 0).unwrap(), baseline + held);
            context.release(source).unwrap();
        }
        assert_eq!(context.outer(0, 0).unwrap(), baseline);
    }
}
