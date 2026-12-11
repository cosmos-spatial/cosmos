use super::event_merge_support::{arc, arc_points, assert_vertex, each_open, fragments, line, line_points, r};
use super::event_merge_support::overlap::segment::q;
use super::fragment_candidates_support::run;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, Result};
use cosmos_intersection::*;
use cosmos_numeric::quadratic_comparison_capacity;

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn merge(
    plan: BoundEventMergePlan<'_, '_, '_, '_, '_>,
    amplitudes: usize,
    work: usize,
    cancel: CancellationToken<'_>,
    check: impl FnOnce(&CompleteEventMerge<'_, '_, '_, '_, '_>),
) -> Result<()> {
    let storage = EventMergeStorage {
        sources: &mut vec![EventSource::default(); plan.source_slots()],
        points: &mut (0..plan.point_slots()).map(|_| EventPointSlot::default()).collect::<Vec<_>>(),
        order: &mut vec![usize::MAX; plan.order_slots()],
        cuts: &mut vec![EventCutSlot::default(); plan.cut_slots()],
        edges: &mut vec![EventEdge::default(); plan.edge_slots()],
        point_sources: &mut [PointCoverageSlot::default(); 16],
        edge_sources: &mut [EdgeCoverageSlot::default(); 16],
        workspace: &mut vec![u32::MAX; work],
        pair_amplitudes: &mut vec![u32::MAX; amplitudes],
    };
    check(&plan.merge(storage, cancel)?);
    Ok(())
}

fn comparison_words(bits: u64) -> usize {
    quadratic_comparison_capacity(bits).unwrap().amplitude_layout().capacity()
}

#[test]
fn pure_line_sorting_covers_wide_original_endpoints() {
    let d = 65537;
    fragments([
        line_points([(1, 1), (0, 1), (0, 1)], [r(0, 1), r(-1, d)], [r(0, 1), r(1, d)]),
        line_points([(0, 1), (1, 1), (0, 1)], [r(-1, d), r(0, 1)], [r(1, d), r(0, 1)]),
    ], |source| {
        run(&each_open(&source), Some(1), [1, 17], TOKEN, |batch| {
            assert_eq!(batch.pairs().len(), 1);
            let old = batch.merge_capacity().unwrap();
            let plan = batch.plan_complete_event_merge(TOKEN).unwrap();
            let work = plan.workspace_layout().capacity();
            let amplitudes = plan.pair_amplitudes_layout().capacity();
            assert_eq!(work, comparison_words(17));
            assert_eq!(amplitudes, 4);
            assert!(work < old.workspace_layout().capacity());
            assert!(amplitudes < old.pair_amplitudes_layout().capacity());
            merge(plan, amplitudes, work, TOKEN, |complete| {
                let events = complete.events();
                assert_eq!((events.point_count(), events.edge_count()), (5, 4));
                assert_vertex(events, 0, [r(-1, d), r(0, 1)]);
                assert_vertex(events, 2, [r(0, 1), r(0, 1)]);
                assert_vertex(events, 4, [r(1, d), r(0, 1)]);
                assert_eq!(events.point_sources(2).unwrap().count(), 2);
                let old_bits = 58 * (10 + 9) + 36;
                assert_eq!(complete.arrangement_rotation_capacity().unwrap().workspace_layout().capacity(),
                           comparison_words(old_bits));
                assert_eq!(complete.canonical_support_capacity().unwrap().workspace_layout().capacity(),
                           comparison_words(old_bits));
            }).unwrap();
        }).unwrap();
    });
}

#[test]
fn rational_circle_root_axis_registers_the_exact_intersection() {
    let ccw = ArcDirection::Counterclockwise;
    fragments([
        arc_points([(1, 3), (0, 1), (4, 9)], [r(1, 1), r(0, 1)], [r(-1, 3), r(0, 1)], ccw),
        arc_points([(-1, 3), (0, 1), (4, 9)], [r(1, 3), r(0, 1)], [r(-1, 1), r(0, 1)], ccw),
    ], |source| {
        run(&each_open(&source), Some(1), [4, 2], TOKEN, |batch| {
            assert_eq!(batch.pairs().len(), 1);
            let generic = batch.merge_capacity().unwrap();
            let plan = batch.plan_complete_event_merge(TOKEN).unwrap();
            // 最大分母的二进制位长为 4，规范轴的正分母许可为 10*4+1。
            let bits = 58 * 41 + 36;
            let work = plan.workspace_layout().capacity();
            let amplitudes = plan.pair_amplitudes_layout().capacity();
            assert_eq!(work, comparison_words(bits));
            assert_eq!(amplitudes, 16 * (bits as usize).div_ceil(32));
            assert!(amplitudes < generic.pair_amplitudes_layout().capacity());
            merge(plan, amplitudes, work, TOKEN, |complete| {
                let events = complete.events();
                assert_eq!((events.point_count(), events.edge_count()), (5, 4));
                assert_vertex(events, 2, [r(0, 1), q((0, 1), true, (1, 3))]);
                assert_eq!(events.point_sources(2).unwrap().count(), 2);
            }).unwrap();
        }).unwrap();
    });
}

#[test]
fn mixed_pair_dominates_ranking_and_preserves_short_slot_errors() {
    fragments([
        arc([0, 0, 4], [2, 0], [-2, 0], ArcDirection::Counterclockwise),
        line_points([(0, 1), (257, 1), (-1, 1)], [r(-3, 1), r(1, 257)], [r(3, 1), r(1, 257)]),
    ], |source| {
        for failure in [None, Some(ErrorCode::InternalInvariantViolation),
                        Some(ErrorCode::RepresentationCapacityExceeded), Some(ErrorCode::Cancelled)] {
            run(&each_open(&source), Some(1), [9, 9], TOKEN, |batch| {
                assert_eq!(batch.pairs().len(), 1);
                let plan = batch.plan_complete_event_merge(TOKEN).unwrap();
                let bits = 58 * 9 + 36;
                let work = plan.workspace_layout().capacity();
                let amplitudes = plan.pair_amplitudes_layout().capacity();
                assert_eq!(work, comparison_words(bits));
                assert_eq!(amplitudes, 16 * (bits as usize).div_ceil(32));
                let state = CancellationState::new();
                if failure == Some(ErrorCode::Cancelled) {
                    state.request_cancel();
                }
                let outcome = merge(
                    plan,
                    amplitudes - usize::from(failure == Some(ErrorCode::RepresentationCapacityExceeded)),
                    work - usize::from(failure.is_some() && failure != Some(ErrorCode::RepresentationCapacityExceeded)),
                    state.token(),
                    |complete| {
                        assert_eq!(failure, None);
                        let events = complete.events();
                        assert_eq!((events.point_count(), events.edge_count()), (6, 6));
                        for (index, positive) in [(2, false), (3, true)] {
                            assert_vertex(events, index, [q((0, 1), positive, (264195, 66049)), r(1, 257)]);
                        }
                    },
                );
                assert_eq!(outcome.err().map(|error| error.code), failure);
            }).unwrap();
        }
    });
}

#[test]
fn empty_disjoint_and_same_carrier_keep_source_topology() {
    let state = CancellationState::new();
    state.request_cancel();
    run(&[], Some(0), [1, 1], TOKEN, |batch| {
        assert_eq!(batch.plan_complete_event_merge(state.token()).err().unwrap().code,
                   ErrorCode::Cancelled);
    }).unwrap();
    run(&[], Some(0), [1, 1], TOKEN, |batch| {
        let plan = batch.plan_complete_event_merge(TOKEN).unwrap();
        assert_eq!(plan.pair_amplitudes_layout().capacity(), 0);
        merge(plan, 0, comparison_words(1), TOKEN, |complete| {
            assert_eq!(complete.events().point_count(), 0);
        }).unwrap();
    }).unwrap();
    fragments([
        arc([0, 0, 4], [2, 0], [-2, 0], ArcDirection::Counterclockwise),
        line([1, 0, -4], [4, -1], [4, 1]),
    ], |source| {
        run(&each_open(&source), Some(0), [3, 3], TOKEN, |batch| {
            assert!(batch.pairs().is_empty());
            let plan = batch.plan_complete_event_merge(TOKEN).unwrap();
            assert_eq!(plan.pair_amplitudes_layout().capacity(), 0);
            assert_eq!(plan.workspace_layout().capacity(), comparison_words(3));
            merge(plan, 0, comparison_words(3), TOKEN, |complete| {
                let events = complete.events();
                assert_eq!((events.source_count(), events.point_count(), events.edge_count()), (2, 4, 2));
                assert_eq!(complete.canonical_support_capacity().unwrap().anchor_amplitudes_layout().capacity(), 16);
            }).unwrap();
        }).unwrap();
    });
    fragments([line([0, 1, 0], [0, 0], [2, 0]), line([0, 1, 0], [3, 0], [1, 0])], |source| {
        run(&each_open(&source), Some(1), [1, 2], TOKEN, |batch| {
            assert_eq!(batch.pairs().len(), 1);
            let plan = batch.plan_complete_event_merge(TOKEN).unwrap();
            let work = plan.workspace_layout().capacity();
            merge(plan, 0, work, TOKEN, |complete| {
                let events = complete.events();
                assert_eq!((events.point_count(), events.edge_count()), (4, 3));
                assert_eq!(events.edge_sources(1).unwrap().count(), 2);
            }).unwrap();
        }).unwrap();
    });
}
