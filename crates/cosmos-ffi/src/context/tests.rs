use super::{Context, WORKING_LIMIT};
use crate::{allocations::range_size, object::Object, status::{BUDGET, HANDLE}};
use cosmos_api::{ErrorCode, RawPoint32, bridge::{self, MaterialBooleanOperation, PointBatch}};

#[test]
fn cancellation_binding_and_publication_keep_peak_and_failure_order() {
    println!("对象 {} 槽 {} 字节", size_of::<Object>(), size_of::<super::Slot>());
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

#[test]
fn algebraic_common_keeps_shared_seeds_and_transfers_only_the_result() {
    use crate::parts::Parts;
    use cosmos_api::{AlgebraicDistanceGeometry, CancellationState};

    let mut context = Context::new(0).unwrap();
    let baseline = context.outer(0, 0).unwrap();
    let seed = bridge::rectangle([0, 0], [10, 10], baseline, context.cancel()).unwrap();
    let source = context.publish_work(Object::Region(seed), 0).unwrap();
    let [a, b] = [1, 2].map(|radius| {
        let object = context.get(source).unwrap();
        let Object::Region(seed) = object else { unreachable!() };
        let outer = context.outer(object.borrowed(None).unwrap(), 0).unwrap();
        let expanded = bridge::offset(seed, radius, outer, context.cancel()).unwrap();
        context.publish_work(Object::AlgebraicRegion(expanded), 0).unwrap()
    });
    let (left, right) = (context.get(a).unwrap(), context.get(b).unwrap());
    let (Object::AlgebraicRegion(x), Object::AlgebraicRegion(y)) = (left, right) else { unreachable!() };
    let resident = context.outer(0, 0).unwrap();
    let covered = left.borrowed(Some(right)).unwrap();
    assert_eq!(covered, resident - baseline + left.borrowed_inline() + right.borrowed_inline());
    let stop = CancellationState::new();
    for (outer, expected) in [(0, ErrorCode::InternalInvariantViolation), (WORKING_LIMIT, ErrorCode::BudgetExceeded)] {
        let err = bridge::intersect_algebraic_all((x, y).into(), outer, stop.token()).err().unwrap();
        assert_eq!(err.code, expected);
    }
    let outer = context.outer(covered, 0).unwrap();
    let parts = bridge::intersect_algebraic_all((x, y).into(), outer, context.cancel()).unwrap();
    let report = context.publish_work(Object::Parts(Parts::AlgebraicIntersection(parts)), 0).unwrap();
    for h in [source, b, a] { context.release(h).unwrap(); }
    let Object::Parts(Parts::AlgebraicIntersection(v)) = context.get(report).unwrap() else { unreachable!() };
    let body = size_of_val(v.area()) + size_of_val(v.contact_curves()) + size_of_val(v.isolated_points());
    let geometry = AlgebraicDistanceGeometry::from(v);
    let bytes = bridge::distance_covered(geometry, v.into()).unwrap();
    let before = context.outer(0, 0).unwrap();
    assert_eq!(bytes, before - baseline + body as u64);
    assert_eq!(context.take_parts(report, WORKING_LIMIT), Err(BUDGET));
    let children = context.take_parts(report, 0).unwrap();
    assert_eq!(context.outer(0, 0).unwrap(), before);
    assert!(matches!(context.get(report), Err(HANDLE)));
    for h in children { context.release(h).unwrap(); }
    assert_eq!(context.outer(0, 0).unwrap(), baseline);
}

#[test]
fn algebraic_wire_keeps_its_curves_and_points_until_both_are_released() {
    use crate::parts::Parts;
    use cosmos_api::{CancellationState, DirectedContour, DirectedFragment, WireSet, bridge::ContourClosure};

    let mut context = Context::new(0).unwrap();
    let baseline = context.outer(0, 0).unwrap();
    let box_region = bridge::rectangle([0, 0], [10, 10], baseline, context.cancel()).unwrap();
    let seed = context.publish_work(Object::Region(box_region), 0).unwrap();
    let source = context.get(seed).unwrap();
    let Object::Region(region) = source else { unreachable!() };
    let fixed = context.outer(source.borrowed(None).unwrap(), 0).unwrap();
    let expanded = bridge::offset(region, 2, fixed, context.cancel()).unwrap();
    let area = context.publish_work(Object::AlgebraicRegion(expanded), 0).unwrap();
    let paths = [
        [DirectedFragment::Segment { start: [-4, 5], end: [14, 5] }],
        [DirectedFragment::Segment { start: [-4, 12], end: [0, 12] }],
    ];
    let wire = WireSet::from_directed_contours(&paths.each_ref().map(|fragments| DirectedContour {
        fragments, closure: ContourClosure::Open,
    })).unwrap();
    let line = context.publish_work(Object::Wire(wire), 0).unwrap();
    let (a, b) = (context.get(area).unwrap(), context.get(line).unwrap());
    let (Object::AlgebraicRegion(r), Object::Wire(w)) = (a, b) else { unreachable!() };
    assert_eq!(a.borrowed(Some(a)).unwrap(), a.borrowed(None).unwrap());
    let covered = a.borrowed(Some(b)).unwrap();
    assert_eq!(covered, a.borrowed(None).unwrap() + b.borrowed(None).unwrap());
    let stop = CancellationState::new();
    for (outer, expected) in [(0, ErrorCode::InternalInvariantViolation), (WORKING_LIMIT, ErrorCode::BudgetExceeded)] {
        let t = stop.token();
        assert_eq!(bridge::clip_algebraic(w, r, false, outer, t).err().unwrap().code, expected);
        assert_eq!(bridge::intersect_wire_algebraic_all(w, r, outer, t).err().unwrap().code, expected);
        assert_eq!(bridge::intersect_wire_boundary(w, r.into(), outer, t).err().unwrap().code, expected);
        assert_eq!(bridge::intersect_boundaries(r.into(), r.into(), outer, t).err().unwrap().code, expected);
    }
    let outer = context.outer(covered, 0).unwrap();
    let value = bridge::intersect_wire_algebraic_all(w, r, outer, context.cancel()).unwrap();
    assert!(!value.curves().is_empty());
    assert_eq!(value.isolated_points().len(), 1);
    let report = context.publish_work(Object::Parts(Parts::AlgebraicWireIntersection(value)), 0).unwrap();
    for h in [seed, area, line] { context.release(h).unwrap(); }
    let before = context.outer(0, 0).unwrap();
    let Object::Parts(Parts::AlgebraicWireIntersection(v)) = context.get(report).unwrap() else { unreachable!() };
    let body = size_of_val(v.curves()) + size_of_val(v.isolated_points());
    assert_eq!(bridge::distance_covered(v.into(), v.into()).unwrap(), before - baseline + body as u64);
    assert_eq!(context.take_parts(report, WORKING_LIMIT), Err(BUDGET));
    let [zero, curves, points] = context.take_parts(report, 0).unwrap();
    assert_eq!(zero, 0);
    assert_eq!(context.outer(0, 0).unwrap(), before);
    context.release(curves).unwrap();
    let last = context.outer(0, 0).unwrap();
    assert!(baseline < last && last < before);
    context.release(points).unwrap();
    assert_eq!(context.outer(0, 0).unwrap(), baseline);
}
