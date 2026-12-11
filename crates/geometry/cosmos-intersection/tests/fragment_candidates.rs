#[allow(dead_code)]
mod event_merge_support;
mod fragment_candidates_support;
#[path = "fragment_candidates/bound_merge.rs"]
mod bound_merge;

use ArcDirection::{Clockwise as CW, Counterclockwise as CCW};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::*;
use std::ops::ControlFlow;
use event_merge_support::overlap::segment::q;
use event_merge_support::{arc, assert_vertex, each_open, fragments, line, line_points, r};
use fragment_candidates_support::{with_candidates, with_measured_candidates, with_merge};

#[test]
fn irrational_interior_extrema_reach_bound_merge() {
    let horizontal = |y: i32, d| {
        line_points(
            [(0, 1), (1, 1), (-y, d)],
            [r(-2, 1), r(y, d)],
            [r(2, 1), r(y, d)],
        )
    };
    fragments(
        [
            arc([0, 0, 2], [1, 1], [-1, 1], CCW),
            horizontal(7, 5),
            horizontal(3, 2),
            arc([0, 0, 2], [1, 1], [-1, 1], CW),
        ],
        |fragments| {
            let contours = each_open(&fragments);
            with_candidates(&contours, 2, CancellationToken::empty(), |batch| {
                let mut pairs = batch.pairs().to_vec();
                pairs.sort_unstable();
                assert_eq!(pairs, [[0, 1], [0, 3]]);
            })
            .unwrap();
            with_candidates(&contours[..2], 1, CancellationToken::empty(), |batch| {
                assert_eq!(batch.pairs(), [[0, 1]]);
                with_merge(batch, |result| {
                    assert_eq!(result.point_count(), 6);
                    assert_eq!(result.edge_count(), 6);
                    for (index, x) in [(2, -1), (3, 1)] {
                        assert_vertex(result, index, [r(x, 5), r(7, 5)]);
                        assert_eq!(result.point_sources(index).unwrap().count(), 2);
                    }
                });
            })
            .unwrap();
        },
    );
}

#[test]
fn closed_axis_contacts_and_same_quadrant_complement() {
    fragments(
        [
            arc([0, 0, 2], [1, -1], [1, 1], CCW),
            line_points(
                [(0, 1), (1, 1), (0, 1)],
                [q((0, 1), true, (2, 1)), r(0, 1)],
                [r(3, 1), r(0, 1)],
            ),
        ],
        |fragments| {
            with_candidates(
                &each_open(&fragments),
                1,
                CancellationToken::empty(),
                |batch| {
                    assert_eq!(batch.pairs(), [[0, 1]]);
                    with_merge(batch, |result| {
                        assert_eq!(result.point_count(), 4);
                        assert_eq!(result.edge_count(), 3);
                        assert_vertex(result, 2, [q((0, 1), true, (2, 1)), r(0, 1)]);
                    });
                },
            )
            .unwrap();
        },
    );
    fragments(
        [
            arc([8, -3, 25], [12, 0], [11, 1], CCW),
            arc([8, -3, 25], [12, 0], [11, 1], CW),
            line([0, 1, 8], [2, -8], [14, -8]),
            line([0, 1, 9], [2, -9], [14, -9]),
            line([0, 1, -1], [12, 1], [14, 1]),
        ],
        |fragments| {
            with_candidates(
                &each_open(&fragments),
                4,
                CancellationToken::empty(),
                |batch| {
                    let mut pairs = batch.pairs().to_vec();
                    pairs.sort_unstable();
                    // [0,4] 只在盒角相碰。圆上 y=1 时短弧只有 (11,1)。
                    assert_eq!(pairs, [[0, 1], [0, 4], [1, 2], [1, 4]]);
                    // 逐对精确求交不经过空间筛选。两个盒的假阳性均不应产生几何交点。
                    let mut actual = Vec::new();
                    for (a, &first) in fragments.iter().enumerate() {
                        for (b, &second) in fragments.iter().enumerate().skip(a + 1) {
                            let capacity = fragment_pair_capacity(first, second, 16, 16).unwrap();
                            let mut work =
                                vec![0; capacity.predicate_workspace_layout().capacity()];
                            if fragments_intersect(
                                first,
                                second,
                                &mut work,
                                &capacity,
                                CancellationToken::empty(),
                            )
                            .unwrap()
                            {
                                actual.push([a, b]);
                            }
                        }
                    }
                    assert_eq!(actual, [[0, 1], [1, 2]]);
                    with_merge(batch, |result| assert_eq!(result.point_count(), 9));
                },
            )
            .unwrap();
        },
    );
}

#[test]
fn two_axis_sweep_matches_independent_closed_rectangle_oracle() {
    const N: usize = 56;
    let points: [[[i32; 2]; 2]; N] = core::array::from_fn(|i| {
        let i = i as i32;
        let low = [i * 5 % 11 - 5, i * 7 % 9 - 4];
        let high = [low[0] + i % 4, low[1] + 1 - i % 3];
        if low == high {
            [low, [low[0], low[1] + 1]]
        } else {
            [low, high]
        }
    });
    let mut expected = Vec::new();
    for a in 0..N {
        for b in (a + 1)..N {
            if (0..2).all(|axis| {
                points[a][0][axis].min(points[a][1][axis])
                    <= points[b][0][axis].max(points[b][1][axis])
                    && points[b][0][axis].min(points[b][1][axis])
                        <= points[a][0][axis].max(points[a][1][axis])
            }) {
                expected.push([a, b]);
            }
        }
    }
    fragments(
        points.map(|[[x0, y0], [x1, y1]]| {
            let (a, b) = (y1 - y0, x0 - x1);
            line([a, b, -a * x0 - b * y0], [x0, y0], [x1, y1])
        }),
        |fragments| {
            with_measured_candidates(
                &each_open(&fragments),
                CancellationToken::empty(),
                |batch| {
                    let mut actual = batch.pairs().to_vec();
                    actual.sort_unstable();
                    assert_eq!(actual, expected);
                },
            )
            .unwrap();

            // 同一整数包围盒参考筛去同侧，直接检查流式扫描的覆盖、方向与唯一性。
            const FIRST: usize = 27;
            let expected: Vec<_> = expected.iter().copied()
                .filter(|&[left, right]| left < FIRST && right >= FIRST).collect();
            assert!(!expected.is_empty());
            let mut actual = Vec::new();
            let capacity = fragment_candidate_capacity(N, 16, 16).unwrap();
            let mut bounds = vec![FragmentBoundsSlot::default(); capacity.bounds_slots()];
            let mut events = vec![usize::MAX; capacity.event_slots()];
            let mut tree = vec![usize::MAX; capacity.cross_tree_slots().unwrap()];
            let mut workspace = vec![0; capacity.workspace_layout().capacity()];
            let cancel = CancellationState::new();
            for stop in [false, true] {
                let outcome = visit_cross_fragment_candidates(&fragments, FIRST, FragmentCandidateWorkspace {
                    bounds: &mut bounds, events: &mut events, tree: &mut tree, workspace: &mut workspace,
                }, &capacity, cancel.token(), |pair| {
                    if stop {
                        cancel.request_cancel();
                        return Ok(ControlFlow::Break(()));
                    }
                    actual.push(pair);
                    Ok(ControlFlow::Continue(()))
                });
                if stop {
                    assert_eq!(outcome.unwrap_err().code, ErrorCode::Cancelled);
                } else {
                    assert_eq!(outcome.unwrap(), ControlFlow::Continue(()));
                    actual.sort_unstable();
                    assert_eq!(actual, expected);
                }
            }
        },
    );
}

#[test]
fn sparse_y_intervals_with_common_x_accept_zero_pair_slots() {
    let mut values: Vec<_> = (0..4096)
        .map(|y| event_merge_support::overlap::segment::common::Input::small(y, 1))
        .collect();
    let ys: Vec<_> = values.iter_mut().map(|y| y.view()).collect();
    let coordinates: Vec<_> = ys
        .iter()
        .map(cosmos_numeric::QuadraticRef::rational)
        .collect();
    fragments([line([0, 1, 0], [0, 0], [1, 0])], |source| {
        let PrimitiveFragment::Segment { line, endpoints } = source[0] else {
            panic!()
        };
        let mut constants: Vec<_> = (0..4096)
            .map(|y| event_merge_support::overlap::segment::common::Input::small(-y, 1))
            .collect();
        let constants: Vec<_> = constants.iter_mut().map(|c| c.view()).collect();
        let segments: Vec<_> = coordinates
            .iter()
            .zip(&constants)
            .map(|(y, c)| PrimitiveFragment::Segment {
                line: RationalLineInput { c, ..line },
                endpoints: [
                    PointInput {
                        x: endpoints[0].x,
                        y,
                    },
                    PointInput {
                        x: endpoints[1].x,
                        y,
                    },
                ],
            })
            .collect();
        let contours: Vec<_> = segments
            .iter()
            .map(|segment| ContourInput {
                fragments: core::slice::from_ref(segment),
                closure: ContourClosure::Open,
            })
            .collect();
        with_candidates(&contours, 0, CancellationToken::empty(), |batch| {
            assert!(batch.pairs().is_empty())
        })
        .unwrap();
    });
}

#[test]
fn capacity_cancellation_and_ordered_contour_connections() {
    let token = CancellationToken::empty();
    assert_eq!(
        fragment_candidate_capacity(usize::MAX, 1, 1)
            .err()
            .unwrap()
            .code,
        ErrorCode::RepresentationCapacityExceeded
    );
    with_candidates(&[], 0, token, |batch| assert!(batch.pairs().is_empty())).unwrap();
    let capacity = fragment_candidate_capacity(0, 1, 1).unwrap();
    let error = count_fragment_candidates(
        &[],
        FragmentCandidateWorkspace {
            bounds: &mut [],
            events: &mut [],
            tree: &mut [],
            workspace: &mut [],
        },
        &capacity,
        token,
    )
    .unwrap_err();
    assert_eq!(error.code, ErrorCode::InternalInvariantViolation);
    fragments(
        [
            line([0, 1, 0], [0, 0], [2, 0]),
            line([0, 1, 0], [2, 0], [0, 0]),
            line([0, 1, 0], [2, 0], [4, 0]),
        ],
        |fragments| {
            let state = CancellationState::new();
            state.request_cancel();
            let contours = [ContourInput {
                fragments: &fragments[..2],
                closure: ContourClosure::Closed,
            }];
            assert_eq!(
                with_candidates(&contours, 0, state.token(), |_| unreachable!())
                    .unwrap_err()
                    .code,
                ErrorCode::Cancelled
            );
            assert_eq!(
                with_candidates(&contours, 0, token, |_| unreachable!())
                    .unwrap_err()
                    .code,
                ErrorCode::RepresentationCapacityExceeded
            );
            with_candidates(&contours, 1, token, |batch| {
                assert_eq!(batch.pairs(), [[0, 1]]);
                with_merge(batch, |result| {
                    assert_eq!(result.source(0).unwrap().previous(), Some(1));
                    assert_eq!(result.source(1).unwrap().next(), Some(0));
                    assert_eq!(result.edge_count(), 1);
                });
            })
            .unwrap();
            let invalid = [ContourInput {
                fragments: &fragments[1..],
                closure: ContourClosure::Open,
            }];
            assert_eq!(
                with_candidates(&invalid, 1, token, |_| unreachable!())
                    .unwrap_err()
                    .code,
                ErrorCode::ContractMismatch
            );
            let invalid = [ContourInput {
                fragments: &fragments[2..],
                closure: ContourClosure::Closed,
            }];
            assert_eq!(
                with_candidates(&invalid, 0, token, |_| unreachable!())
                    .unwrap_err()
                    .code,
                ErrorCode::ContractMismatch
            );
        },
    );
}

#[test]
fn qualified_pair_still_checks_narrow_width_pair_kind_and_short_storage() {
    let token = CancellationToken::empty();
    fragments([
        arc([0, 0, 4], [2, 0], [-2, 0], CCW),
        line([0, 1, -1], [-3, 1], [3, 1]),
    ], |source| {
        let inputs = each_open(&source);
        with_candidates(&inputs, 1, token, |batch| with_merge(batch, |events| {
            let facts = events.qualified_contours().unwrap();
            assert!(core::ptr::eq(facts.contours(), &inputs[..]));
            let [arc, line] = [facts.fragment(0, 0).unwrap(), facts.fragment(1, 0).unwrap()];
            let [a, b] = source;
            let capacity = fragment_pair_capacity(a, b, 16, 16).unwrap();
            let mut work = vec![0; capacity.workspace_layout().capacity()];
            let mut output = vec![0; capacity.output_layout().capacity()];
            assert_eq!(qualified_fragment_pair_intersection(arc, line, &mut work, &mut output, &capacity, token).unwrap().len(), 2);
            for capacity in [fragment_pair_capacity(a, b, 1, 1).unwrap(), fragment_pair_capacity(b, b, 16, 16).unwrap()] {
                let mut work = vec![0; capacity.workspace_layout().capacity()];
                let mut output = vec![0; capacity.output_layout().capacity()];
                assert_eq!(qualified_fragment_pair_intersection(arc, line, &mut work, &mut output, &capacity, token)
                    .err().unwrap().code, ErrorCode::InternalInvariantViolation);
            }
            assert_eq!(qualified_fragment_pair_intersection(arc, line, &mut [], &mut output, &capacity, token)
                .err().unwrap().code, ErrorCode::InternalInvariantViolation);
        })).unwrap();
    });
}

#[test]
fn qualified_cross_scan_checks_later_arc_before_early_exit() {
    let token = CancellationToken::empty();
    fragments([
        line([0, 1, 0], [-3, 0], [3, 0]),
        line([0, 1, 0], [-1, 0], [1, 0]),
        arc([0, 0, 4], [2, 0], [0, 3], CCW),
    ], |source| {
        let batch = each_open(&source);
        let err = with_candidates(&batch, 2, token, |_| panic!("后续非法弧未退出"))
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::InternalInvariantViolation);
        let capacity = fragment_candidate_capacity(3, 8, 8).unwrap();
        let err = visit_cross_qualified_candidates(&source, 1, FragmentCandidateWorkspace {
            bounds: &mut vec![FragmentBoundsSlot::default(); capacity.bounds_slots()],
            events: &mut vec![0; capacity.event_slots()],
            tree: &mut vec![0; capacity.cross_tree_slots().unwrap()],
            workspace: &mut vec![0; capacity.workspace_layout().capacity()],
        }, &capacity, token, |_, _| panic!("原片未全部核验便回调"))
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::InternalInvariantViolation);
    });
}
