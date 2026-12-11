mod arrangement_components_fixture;
#[allow(dead_code)]
mod canonical_support_fixture;
#[allow(dead_code)]
mod event_merge_support;
#[allow(dead_code)]
mod fragment_candidates_support;

use ArcDirection::{Clockwise as CW, Counterclockwise as CCW};
use SourceDirection::{Forward, Reverse};
use arrangement_components_fixture::{TOKEN, complete, with_components, with_rotation};
use canonical_support_fixture::assert_exact;
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::{ArcDirection, ArrangementComponents, SourceDirection};
use event_merge_support::{arc, each_open, fragments, line, overlap::segment::q, p, r};

#[test]
fn long_partial_arcs_split_at_both_extrema_in_traversal_order() {
    for (start, end, cuts) in [
        ([3, 4], [4, 3], [[-5, 0], [5, 0]]),
        ([4, -3], [3, -4], [[5, 0], [-5, 0]]),
    ] {
        fragments([arc([0, 0, 25], start, end, CCW), arc([0, 0, 25], end, start, CW)], |input| {
            complete(&each_open(&input), |result| {
                assert_eq!(result.rotation().events().edge_count(), 1);
                assert_eq!(result.vertex_count(), 4);
                assert_eq!(result.half_edge_count(), 6);
                assert_eq!(result.components().len(), 1);
                assert_eq!(result.cycle_count(), 1);
                let chain = result.subedges(0).unwrap();
                assert_eq!(chain.len(), 3);
                let expected = [start, cuts[0], cuts[1], end];
                for (i, child) in chain.enumerate() {
                    let forward = result.half_edge(2 * child).unwrap();
                    assert_exact(result.point(forward.endpoints[0]).unwrap(), p(expected[i]));
                    assert_exact(result.point(forward.endpoints[1]).unwrap(), p(expected[i + 1]));
                    assert_eq!(forward.atom, 0);
                    for (half, directions) in [(2 * child, [Forward, Reverse]), (forward.twin, [Reverse, Forward])] {
                        let mut sources = result.sources(half).unwrap().collect::<Vec<_>>();
                        sources.sort_unstable_by_key(|&(source, _)| source);
                        assert_eq!(sources, [(0, directions[0]), (1, directions[1])]);
                    }
                }
                let external = &result.components()[0];
                assert_exact(result.point(external.leftmost_vertex).unwrap(), p([-5, 0]));
                assert_eq!(result.boundary_cycle(external.exterior_cycle).unwrap().count(), 6);
            });
        });
    }
}

#[test]
fn only_strictly_interior_extrema_create_vertices() {
    for (start, end, roots) in [
        ([0, -5], [3, 4], &[[5, 0]][..]),
        ([0, 5], [0, -5], &[[-5, 0]][..]),
        ([5, 0], [0, 5], &[][..]),
        ([4, 3], [3, 4], &[][..]),
    ] {
        fragments([arc([0, 0, 25], start, end, CCW)], |input| {
            complete(&each_open(&input), |result| {
                assert_eq!(result.rotation().events().point_count(), 2);
                assert_eq!(result.vertex_count(), 2 + roots.len());
                assert_eq!(result.subedges(0).unwrap().len(), 1 + roots.len());
                for (i, &point) in roots.iter().enumerate() {
                    assert_exact(result.point(2 + i).unwrap(), p(point));
                }
            });
        });
    }
}

#[test]
fn nested_circles_keep_separate_exterior_cycles_and_exact_minima() {
    fragments([
        arc([0, 0, 25], [3, 4], [-3, 4], CCW),
        arc([0, 0, 25], [-3, 4], [3, 4], CCW),
        arc([1, 0, 2], [2, 1], [0, 1], CCW),
        arc([1, 0, 2], [0, 1], [2, 1], CCW),
    ], |input| {
        complete(&each_open(&input), |result| {
            assert_eq!(result.vertex_count(), 8);
            assert_eq!(result.components().len(), 2);
            assert_eq!(result.cycle_count(), 4);
            for (id, (group, minimum)) in [
                (0, p([-5, 0])),
                (1, [q((1, 1), false, (2, 1)), r(0, 1)]),
            ].into_iter().enumerate() {
                let component = &result.components()[id];
                assert_exact(result.point(component.leftmost_vertex).unwrap(), minimum);
                assert_eq!(result.component_of_vertex(component.leftmost_vertex), Some(id));
                let external = result.boundary_cycle(component.exterior_cycle).unwrap().collect::<Vec<_>>();
                assert_eq!(external.len(), 4);
                assert_cycle_sources(result, component.exterior_cycle, Reverse, |source| source / 2 == group);
                let opposite = result.half_edge(external[0]).unwrap().right_cycle;
                assert_ne!(opposite, component.exterior_cycle);
                assert_cycle_sources(result, opposite, Forward, |source| source / 2 == group);
            }
        });
    });
}

#[test]
fn tangent_circles_share_an_existing_left_extremum_and_use_outer_germ() {
    fragments([
        arc([0, 0, 25], [0, 5], [0, -5], CCW),
        arc([0, 0, 25], [0, -5], [0, 5], CCW),
        arc([-3, 0, 4], [-3, 2], [-3, -2], CCW),
        arc([-3, 0, 4], [-3, -2], [-3, 2], CCW),
    ], |input| {
        complete(&each_open(&input), |result| {
            assert_eq!(result.rotation().events().point_count(), 5);
            assert_eq!(result.vertex_count(), 7);
            assert_eq!(result.components().len(), 1);
            assert_eq!(result.cycle_count(), 3);
            let component = &result.components()[0];
            assert_eq!(component.leftmost_vertex, 0);
            assert_exact(result.point(component.leftmost_vertex).unwrap(), p([-5, 0]));
            assert_eq!(result.outgoing(component.leftmost_vertex).unwrap().count(), 4);
            assert_cycle_sources(result, component.exterior_cycle, Reverse, |source| source < 2);
            assert_eq!(result.boundary_cycle(component.exterior_cycle).unwrap().count(), 4);
        });
    });
}

#[test]
fn west_sector_wraps_below_and_includes_east_tangent() {
    for high in [-1, 0] {
        fragments([
            line([1, 1, 0], [0, 0], [2, -2]),
            line([1, 0, -2], [2, -2], [2, high]),
            line([high, -2, 0], [2, high], [0, 0]),
        ], |input| {
            complete(&each_open(&input), |result| {
                assert_eq!(result.components().len(), 1);
                assert_eq!(result.cycle_count(), 2);
                let component = &result.components()[0];
                assert_eq!(component.leftmost_vertex, 0);
                assert_cycle_sources(result, component.exterior_cycle, Reverse, |_| true);
                assert_eq!(result.boundary_cycle(component.exterior_cycle).unwrap().count(), 3);
            });
        });
    }
    fragments([line([1, 0, 0], [0, 0], [0, -2])], |input| {
        complete(&each_open(&input), |result| {
            let component = &result.components()[0];
            assert_exact(result.point(component.leftmost_vertex).unwrap(), p([0, -2]));
            assert_eq!(result.boundary_cycle(component.exterior_cycle).unwrap().count(), 2);
        });
    });
}

#[test]
fn empty_short_storage_and_cancellation_have_distinct_outcomes() {
    complete(&[], |result| {
        assert_eq!(result.vertex_count(), 0);
        assert_eq!(result.half_edge_count(), 0);
        assert_eq!(result.cycle_count(), 0);
        assert!(result.components().is_empty());
    });
    fragments([arc([0, 0, 25], [3, 4], [4, 3], CCW)], |input| {
        with_rotation(&each_open(&input), |rotation| {
            for short in [[1, 0, 0], [0, 1, 0], [0, 0, 1]] {
                let err = with_components(rotation, short, TOKEN, |_| panic!("短槽不应发布结果")).unwrap_err();
                assert_eq!(err.code, ErrorCode::InternalInvariantViolation);
            }
            let state = CancellationState::new();
            state.request_cancel();
            let err = with_components(rotation, [0; 3], state.token(), |_| panic!("取消后不应发布结果")).unwrap_err();
            assert_eq!(err.code, ErrorCode::Cancelled);
        });
    });
}

fn assert_cycle_sources(
    result: &ArrangementComponents<'_, '_, '_, '_>,
    cycle: usize,
    expected: SourceDirection,
    source_check: impl Fn(usize) -> bool,
) {
    for half in result.boundary_cycle(cycle).unwrap() {
        let mut sources = result.sources(half).unwrap();
        let (source, direction) = sources.next().unwrap();
        assert!(source_check(source));
        assert_eq!(direction, expected);
        assert!(sources.next().is_none());
    }
}
