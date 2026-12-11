use super::{
    WORKING_SET_LIMIT, geometry_control_bytes, preparation_control_bytes,
    publish_raw_directed_region, run,
};
use crate::{
    PublishedRegionGeometry, boolean_published_regions,
    event_merge_support::{arc, each_open, fragments, line},
    fixture::circle,
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::{
    ArcDirection::{Clockwise, Counterclockwise}, ContourClosure::Closed, ContourInput,
    MaterialBooleanOperation::{Intersection, Union},
};
use cosmos_numeric::IntegerSign;
use cosmos_region_boundary::RegionComponentKind::{Exterior, Hole, Interior};
use cosmos_runtime::{LedgerState, ResourceLedger};
use cosmos_support_checker::{ContourRelationKind, RawContourBatch, recognize_raw_contour_relation};
use core::mem::size_of;

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn annular_pad_keeps_its_clockwise_hole_and_can_be_filled() {
    let [a, b] = circle(0, 4, Counterclockwise);
    let [c, d] = circle(0, 2, Clockwise);
    let pad = fragments([a, b, c, d], |sources| {
        publish_raw_directed_region(&[
            ContourInput { fragments: &sources[..2], closure: Closed },
            ContourInput { fragments: &sources[2..], closure: Closed },
        ], TOKEN).unwrap()
    });
    let [a, b] = circle(0, 2, Counterclockwise);
    let plug = fragments([a, b], |sources| {
        publish_raw_directed_region(&[ContourInput { fragments: &sources, closure: Closed }], TOKEN).unwrap()
    });
    assert_eq!((pad.point_count(), pad.edge_count(), pad.walk_count()), (4, 4, 2));
    assert_eq!(pad.component_count(), 3);
    let kinds: Vec<_> = (0..pad.component_count())
        .map(|index| pad.component(index).unwrap().kind).collect();
    assert_eq!(kinds, [Exterior, Interior, Hole]);
    for id in 0..pad.edge_count() {
        let edge = pad.edge(id).unwrap();
        match pad.component(edge.right_component).unwrap().kind {
            Exterior => assert!(matches!(edge.geometry,
                PublishedRegionGeometry::Arc { radius_squared, direction: Counterclockwise, .. }
                if radius_squared.numerator_limbs() == [16] && radius_squared.denominator_limbs() == [1])),
            Hole => assert!(matches!(edge.geometry,
                PublishedRegionGeometry::Arc { radius_squared, direction: Clockwise, .. }
                if radius_squared.numerator_limbs() == [4] && radius_squared.denominator_limbs() == [1])),
            Interior => panic!("边界右侧不能是材料内部"),
        }
    }
    let overlap = boolean_published_regions(&pad, &plug, Intersection, TOKEN).unwrap();
    assert_eq!((overlap.edge_count(), overlap.component_count()), (0, 1));
    let filled = boolean_published_regions(&pad, &plug, Union, TOKEN).unwrap();
    drop((pad, plug));
    assert_eq!((filled.edge_count(), filled.walk_count(), filled.component_count()), (2, 1, 2));
    for id in 0..filled.edge_count() {
        assert!(matches!(filled.edge(id).unwrap().geometry,
            PublishedRegionGeometry::Arc { radius_squared, direction: Counterclockwise, .. }
            if radius_squared.numerator_limbs() == [16] && radius_squared.denominator_limbs() == [1]));
    }

    let [a, b] = circle(0, 4, Counterclockwise);
    let [c, d] = circle(0, 2, Counterclockwise);
    fragments([a, b, c, d], |sources| {
        let error = publish_raw_directed_region(&[
            ContourInput { fragments: &sources[..2], closure: Closed },
            ContourInput { fragments: &sources[2..], closure: Closed },
        ], TOKEN).err().unwrap();
        assert_eq!(error.code, ErrorCode::CandidateRejected);
    });
}

#[test]
fn open_fragments_form_boundary_but_a_bridge_or_reversed_repeat_is_rejected() {
    fragments([
        line([0, 1, 0], [-2, 0], [2, 0]),
        arc([0, 0, 4], [2, 0], [-2, 0], Counterclockwise),
        line([0, 1, 0], [2, 0], [-2, 0]),
    ], |sources| {
        let inputs = each_open(&sources);
        let cap = publish_raw_directed_region(&inputs[..2], TOKEN).unwrap();
        assert_eq!((cap.point_count(), cap.edge_count(), cap.walk_count(), cap.component_count()),
            (2, 2, 1, 2));
        assert!((0..cap.edge_count()).any(|id| matches!(cap.edge(id).unwrap().geometry,
            PublishedRegionGeometry::Arc { direction: Counterclockwise, .. })));
        for invalid in [&inputs[..1], &inputs[..]] {
            let error = publish_raw_directed_region(invalid, TOKEN).err().unwrap();
            assert_eq!(error.code, ErrorCode::CandidateRejected);
        }
    });
}

#[test]
fn crossing_report_does_not_authorize_material_for_a_bow_tie() {
    fragments([
        line([1, -1, 0], [0, 0], [4, 4]),
        line([0, 1, -4], [4, 4], [0, 4]),
        line([1, 1, -4], [0, 4], [4, 0]),
        line([0, 1, 0], [4, 0], [0, 0]),
    ], |sources| {
        let contours = [ContourInput { fragments: &sources, closure: Closed }];
        let conclusion = recognize_raw_contour_relation(&contours, TOKEN).unwrap();
        assert_eq!(conclusion.report().unwrap().kind(), ContourRelationKind::Crossing);
        let error = publish_raw_directed_region(&contours, TOKEN).err().unwrap();
        assert_eq!(error.code, ErrorCode::CandidateRejected);
    });
}

#[test]
fn exteriors_tangent_at_one_point_keep_two_material_components() {
    let [a, b] = circle(0, 2, Counterclockwise);
    let [c, d] = circle(4, 2, Counterclockwise);
    fragments([a, b, c, d], |sources| {
        let result = publish_raw_directed_region(&[
            ContourInput { fragments: &sources[..2], closure: Closed },
            ContourInput { fragments: &sources[2..], closure: Closed },
        ], TOKEN).unwrap();
        assert_eq!((result.point_count(), result.edge_count(), result.walk_count()), (3, 4, 2));
        assert_eq!(result.component_count(), 3);
        let [a, b] = [0, 1].map(|id| result.walk(id).unwrap().left_component);
        assert_ne!(a, b);
        for id in [a, b] {
            assert_eq!(result.component(id).unwrap().kind, Interior);
        }
        let tangent = (0..result.point_count()).find(|&id| {
            let [x, y] = result.point(id).unwrap().0;
            x.radical().is_none() && y.radical().is_none()
                && matches!(x.center().sign(), IntegerSign::Positive)
                && x.center().numerator_limbs() == [2] && x.center().denominator_limbs() == [1]
                && y.center().numerator_limbs().is_empty()
        }).unwrap();
        for id in 0..result.edge_count() {
            assert!(result.edge(id).unwrap().endpoints.contains(&tangent));
        }
    });
}

#[test]
fn empty_batch_is_exterior_and_a_late_invalid_declaration_is_an_error() {
    let empty = publish_raw_directed_region(&[], TOKEN).unwrap();
    assert_eq!((empty.point_count(), empty.edge_count(), empty.walk_count()), (0, 0, 0));
    assert_eq!(empty.component_count(), 1);
    let exterior = empty.component(0).unwrap();
    assert_eq!(exterior.kind, Exterior);
    assert_eq!(exterior.member_count(), 0);

    let [a, b] = circle(0, 2, Counterclockwise);
    fragments([a, b, line([0, 1, -5], [0, 5], [2, 5])], |sources| {
        for bad in [&sources[2..], &sources[2..2]] {
            let error = publish_raw_directed_region(&[
                ContourInput { fragments: &sources[..2], closure: Closed },
                ContourInput { fragments: bad, closure: Closed },
            ], TOKEN).err().unwrap();
            assert_eq!(error.code, ErrorCode::ContractMismatch);
        }
    });
}

#[test]
fn budget_and_final_cancellation_release_scratch_and_retry_on_same_batch() {
    fragments(circle(0, 2, Counterclockwise), |sources| {
        let contours = [ContourInput { fragments: &sources, closure: Closed }];
        let batch = RawContourBatch::measure(&contours, WORKING_SET_LIMIT,
            preparation_control_bytes(), TOKEN).unwrap();
        let borrowed = batch.borrowed_bytes();
        let exit = geometry_control_bytes().unwrap();
        let success = ResourceLedger::new(borrowed, exit, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        let published = run(&batch, &success, TOKEN, || {}).unwrap();
        let allocation = published.borrowed_bytes().unwrap() - size_of::<crate::PublishedRegion>() as u64;
        let finished = success.snapshot();
        assert_eq!((finished.state, finished.used, finished.pending),
            (LedgerState::ClosedWithResult, exit + allocation, 0));
        drop(published);

        let limit = finished.high_water - 1;
        let tight = ResourceLedger::new(borrowed, exit, limit, limit).unwrap();
        let error = run(&batch, &tight, TOKEN, || panic!("短预算不得进入提交"))
            .err().unwrap();
        assert_eq!(error.code, ErrorCode::BudgetExceeded);
        assert!(tight.snapshot().high_water > borrowed + exit);

        let cancel = CancellationState::new();
        let ledger = ResourceLedger::new(borrowed, exit, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        let error = run(&batch, &ledger, cancel.token(), || {
            let pending = ledger.snapshot();
            assert_eq!((pending.state, pending.used, pending.pending),
                (LedgerState::Open, exit + allocation, 0));
            assert!(pending.high_water > borrowed + pending.used);
            cancel.request_cancel();
        }).err().unwrap();
        assert_eq!(error.code, ErrorCode::Cancelled);
        for failed in [&tight, &ledger] {
            let snapshot = failed.snapshot();
            assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, exit, 0));
        }
        let error = publish_raw_directed_region(&contours, cancel.token()).err().unwrap();
        assert_eq!(error.code, ErrorCode::Cancelled);
        let retried = publish_raw_directed_region(&contours, TOKEN).unwrap();
        assert_eq!((retried.edge_count(), retried.walk_count()), (2, 1));
    });
}
