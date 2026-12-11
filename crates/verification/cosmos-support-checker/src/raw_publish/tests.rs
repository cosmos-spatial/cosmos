use super::{WORKING_SET_LIMIT, control, publish_raw_support, run};
use crate::{SupportCarrier, SupportPoint, event_merge_support::{arc, fragments, line}};
use crate::RawContourBatch;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::{
    ArcDirection::{Clockwise, Counterclockwise}, ContourClosure::{Closed, Open}, ContourInput,
    FragmentIntersectionComponent, SourceDirection::{Forward, Reverse},
    fragment_pair_capacity, fragment_pair_intersection,
};
use cosmos_numeric::IntegerSign;
use cosmos_runtime::{LedgerState, ResourceLedger};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn raw_support_publishes_both_irrational_crossings() {
    let result = fragments([
        arc([0, 0, 4], [2, 0], [-2, 0], Counterclockwise),
        line([0, 1, -1], [-3, 1], [3, 1]),
    ], |row| publish_raw_support(&crate::event_merge_support::each_open(&row), TOKEN).unwrap());
    assert_eq!((result.point_count(), result.edge_count(), result.source_count()), (6, 6, 2));
    let roots: Vec<_> = (0..result.point_count()).filter_map(|i| {
        result.point(i).unwrap().0[0].radical()
    }).collect();
    use cosmos_numeric::QuadraticBranch::{Negative, Positive};
    assert!(matches!(roots.as_slice(), [(Negative, _), (Positive, _)]));
    assert!(roots.iter().all(|(_, value)| value.numerator_limbs() == [3] && value.denominator_limbs() == [1]));
}

#[test]
fn raw_support_publishes_exact_self_contact_after_input_drop() {
    let published = fragments([
        line([0, 1, 0], [4, 0], [-4, 0]),
        line([1, 0, 4], [-4, 0], [-4, 1]),
        line([0, 1, -1], [-4, 1], [-1, 1]),
        arc([0, 1, 1], [-1, 1], [1, 1], Counterclockwise),
    ], |row| publish_raw_support(&[ContourInput { fragments: &row, closure: Open }], TOKEN).unwrap());

    assert_eq!((published.point_count(), published.edge_count(), published.source_count()), (6, 6, 4));
    // 下半圆与底边仅在 (0,0) 相切，线和弧都须在该点切成两条真实入射边。
    let touch = (0..published.point_count()).find(|&index| {
        integer_point(published.point(index).unwrap()) == [0, 0]
    }).unwrap();
    let mut incident = Vec::new();
    for index in 0..published.edge_count() {
        let edge = published.edge(index).unwrap();
        let [start, end] = edge.endpoints;
        if !edge.endpoints.contains(&touch) {
            continue;
        }
        let other = if start == touch { end } else { start };
        let is_arc = matches!(edge.carrier, SupportCarrier::Circle { .. });
        assert_eq!(edge.subinterval_count(), 1);
        let piece = published.subinterval(index, 0).unwrap();
        let (source, direction) = piece.sources().next().unwrap();
        assert_eq!(piece.sources().len(), 1);
        let source = published.source(source).unwrap();
        assert_eq!(source.closure, Open);
        let other = integer_point(published.point(other).unwrap());
        incident.push((other, is_arc, source.contour, source.fragment, direction));
    }
    incident.sort_unstable_by_key(|row| row.0);
    assert_eq!(incident, [
        ([-4, 0], false, 0, 0, Reverse),
        ([-1, 1], true, 0, 3, Forward),
        ([1, 1], true, 0, 3, Forward),
        ([4, 0], false, 0, 0, Reverse),
    ]);
}

#[test]
fn raw_support_keeps_both_arc_traversals_and_intersects_the_published_edge() {
    let published = fragments([
        arc([0, 0, 4], [-2, 0], [2, 0], Counterclockwise),
        arc([0, 0, 4], [2, 0], [-2, 0], Clockwise),
    ], |row| publish_raw_support(&[ContourInput { fragments: &row, closure: Closed }], TOKEN).unwrap());

    assert_eq!((published.point_count(), published.edge_count(), published.source_count()), (2, 1, 2));
    let edge = published.edge(0).unwrap();
    assert_eq!(edge.endpoints.map(|i| integer_point(published.point(i).unwrap())), [[-2, 0], [2, 0]]);
    assert_eq!(edge.subinterval_count(), 1);
    let interval = published.subinterval(0, 0).unwrap();
    let mut sources = interval.sources().collect::<Vec<_>>();
    sources.sort_unstable_by_key(|row| row.0);
    assert_eq!(sources, [(0, Forward), (1, Reverse)]);
    for id in 0..2 {
        let source = published.source(id).unwrap();
        assert_eq!((source.contour, source.fragment, source.closure), (0, id, Closed));
        assert_eq!((source.previous, source.next), (Some(1 - id), Some(1 - id)));
    }

    let limbs = published.edge_input(0, TOKEN).unwrap();
    let mut scratch = vec![0; limbs.reborrow_workspace_layout(TOKEN).unwrap().capacity()];
    let borrowed = limbs.reborrow(&mut scratch, TOKEN).unwrap();
    let view = borrowed.view(&mut scratch, TOKEN).unwrap();
    let arc = view.fragment();
    let (h, e) = borrowed.component_bits();
    fragments([line([1, 0, 0], [0, -3], [0, 3])], |[cut]| {
        let plan = fragment_pair_capacity(arc, cut, h.max(2), e.max(2)).unwrap();
        let mut work = vec![0; plan.workspace_layout().capacity()];
        let mut output = vec![0; plan.output_layout().capacity()];
        let hit = fragment_pair_intersection(arc, cut, &mut work, &mut output, &plan, TOKEN).unwrap();
        assert_eq!(hit.len(), 1);
        let Some(FragmentIntersectionComponent::Point(point)) = hit.get(0) else { panic!("应与冻结下半圆相交于一点") };
        assert_eq!(integer_point(SupportPoint::from_intersection(&point)), [0, -2]);
    });
}

#[test]
fn raw_support_accepts_empty_batch_and_rejects_late_invalid_contours() {
    let empty = publish_raw_support(&[], TOKEN).unwrap();
    assert_eq!((empty.point_count(), empty.edge_count(), empty.source_count(), empty.contour_count()), (0, 0, 0, 0));
    fragments([
        line([0, 1, 0], [0, 0], [2, 0]),
        line([0, 1, -1], [0, 1], [2, 1]),
        line([0, 1, -2], [0, 2], [2, 2]),
    ], |row| {
        for (invalid, closure) in [(&row[..0], Open), (&row[1..], Open), (&row[1..2], Closed)] {
            let error = publish_raw_support(&[
                ContourInput { fragments: &row[..1], closure: Open },
                ContourInput { fragments: invalid, closure },
            ], TOKEN).err().unwrap();
            assert_eq!(error.code, ErrorCode::ContractMismatch);
        }
    });
}

#[test]
fn raw_support_budget_and_final_cancellation_release_all_storage() {
    fragments([
        arc([2, -3, 2], [3, -2], [1, -2], Counterclockwise),
        arc([2, -3, 2], [1, -2], [3, -2], Counterclockwise),
    ], |row| {
        let contours = [ContourInput { fragments: &row, closure: Closed }];
        let batch = RawContourBatch::measure(&contours, WORKING_SET_LIMIT, control::preparation_bytes().unwrap(), TOKEN).unwrap();
        let borrowed = batch.borrowed_bytes();
        let exit = control::geometry_bytes().unwrap();
        let ledger = |limit| ResourceLedger::new(borrowed, exit, limit, limit).unwrap();

        let successful = ledger(WORKING_SET_LIMIT);
        let published = run(&batch, &successful, TOKEN, || {}).unwrap();
        assert_eq!((published.point_count(), published.edge_count()), (2, 2));
        assert!(published.point(0).unwrap().0[0].radical().is_some());
        let finished = successful.snapshot();
        assert_eq!((finished.state, finished.pending), (LedgerState::ClosedWithResult, 0));
        assert!(finished.used > exit);
        assert!(finished.high_water > borrowed + finished.used);
        drop(published);

        let tight = ledger(finished.high_water - 1);
        let error = run(&batch, &tight, TOKEN, || panic!("预算不足时不能进入提交")).err().unwrap();
        assert_eq!(error.code, ErrorCode::BudgetExceeded);
        assert!(tight.snapshot().high_water > borrowed + exit);

        let cancel = CancellationState::new();
        let cancelled = ledger(WORKING_SET_LIMIT);
        let error = run(&batch, &cancelled, cancel.token(), || {
            let prepared = cancelled.snapshot();
            assert_eq!((prepared.state, prepared.used, prepared.pending), (LedgerState::Open, finished.used, 0));
            cancel.request_cancel();
        }).err().expect("最后一次取消必须阻止发布");
        assert_eq!(error.code, ErrorCode::Cancelled);
        for failed in [&tight, &cancelled] {
            let state = failed.snapshot();
            assert_eq!((state.state, state.used, state.pending), (LedgerState::Sealed, exit, 0));
        }
        assert_eq!(publish_raw_support(&contours, cancel.token()).err().unwrap().code, ErrorCode::Cancelled);
        assert_eq!(publish_raw_support(&contours, TOKEN).unwrap().edge_count(), 2);
    });
}

fn integer_point(point: SupportPoint<'_>) -> [i32; 2] {
    point.0.map(|coord| {
        assert!(coord.radical().is_none());
        let value = coord.center();
        assert_eq!(value.denominator_limbs(), [1]);
        let magnitude = match value.numerator_limbs() {
            [] => 0,
            &[limb] => i32::try_from(limb).unwrap(),
            _ => panic!("夹具坐标应是单字整数"),
        };
        match value.sign() {
            IntegerSign::Negative => -magnitude,
            IntegerSign::Positive => magnitude,
            IntegerSign::Zero => {
                assert_eq!(magnitude, 0);
                0
            }
        }
    })
}
