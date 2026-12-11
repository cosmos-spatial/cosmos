#[allow(dead_code)]
mod event_merge_support;

use ArcDirection::{Clockwise as CW, Counterclockwise as CCW};
use SourceDirection::{Forward as F, Reverse as R};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::*;
use event_merge_support::overlap::segment::q;
use event_merge_support::*;

#[test]
fn nested_overlap_is_split_for_every_covering_source() {
    fragments(
        [
            line([0, 1, 0], [0, 0], [8, 0]),
            line([0, -2, 0], [10, 0], [2, 0]),
            line([0, 2, 0], [3, 0], [5, 0]),
            line([1, 0, -4], [4, -2], [4, 2]),
        ],
        |fragments| {
            merge(
                &each_open(&fragments),
                &[[0, 3], [3, 0], [0, 3]],
                |result| {
                    let expected = [
                        [0, 0],
                        [2, 0],
                        [3, 0],
                        [4, -2],
                        [4, 0],
                        [4, 2],
                        [5, 0],
                        [8, 0],
                        [10, 0],
                    ];
                    assert_eq!(result.point_count(), expected.len());
                    for (index, coords) in expected.into_iter().enumerate() {
                        assert_vertex(result, index, p(coords));
                    }
                    assert_eq!(result.edge_count(), 8);
                    assert_eq!(coverage(result, 0, 1, 0), [(0, F)]);
                    assert_eq!(coverage(result, 1, 2, 0), [(0, F), (1, R)]);
                    assert_eq!(coverage(result, 2, 4, 0), [(0, F), (1, R), (2, F)]);
                    assert_eq!(coverage(result, 4, 6, 0), [(0, F), (1, R), (2, F)]);
                    assert_eq!(coverage(result, 6, 7, 0), [(0, F), (1, R)]);
                    assert_eq!(coverage(result, 7, 8, 0), [(1, R)]);
                    assert_eq!(coverage(result, 3, 4, 3), [(3, F)]);
                    assert_eq!(coverage(result, 4, 5, 3), [(3, F)]);
                    assert_eq!(
                        point_sources(result, 4),
                        [0, 1, 2, 3].map(|i| (i, PointPosition::Interior))
                    );
                    assert_eq!(
                        point_sources(result, 1),
                        [(0, PointPosition::Interior), (1, PointPosition::End)]
                    );
                },
            );
        },
    );
}

#[test]
fn independently_constructed_irrational_pair_points_share_vertex() {
    fragments(
        [
            arc([0, 0, 4], [2, 0], [-2, 0], CCW),
            arc([0, 2, 4], [-2, 2], [2, 2], CCW),
            line([0, 1, -1], [-2, 1], [2, 1]),
        ],
        |fragments| {
            merge(
                &each_open(&fragments),
                &[[0, 1], [0, 2], [1, 2]],
                |result| {
                    assert_eq!(result.point_count(), 8);
                    assert_eq!(result.edge_count(), 9);
                    for (point, positive) in [(3, false), (4, true)] {
                        assert_vertex(result, point, [q((0, 1), positive, (3, 1)), r(1, 1)]);
                        assert_eq!(
                            point_sources(result, point),
                            [0, 1, 2].map(|i| (i, PointPosition::Interior))
                        );
                    }
                    for edge in 0..result.edge_count() {
                        assert_eq!(result.edge_sources(edge).unwrap().count(), 1);
                    }
                },
            );
        },
    );
}

#[test]
fn complementary_arcs_and_a_wrap_interval_stay_distinct() {
    fragments(
        [
            arc([0, 0, 4], [-2, 0], [2, 0], CCW),
            arc([0, 0, 4], [-2, 0], [2, 0], CW),
            arc([0, 0, 4], [2, 0], [0, -2], CW),
        ],
        |fragments| {
            let contours = each_open(&fragments);
            merge(&contours[..2], &[[0, 1]], |result| {
                assert_eq!(result.point_count(), 2);
                assert_eq!(result.edge_count(), 2);
                assert_eq!(coverage(result, 0, 1, 0), [(0, F)]);
                assert_eq!(coverage(result, 1, 0, 0), [(1, R)]);
            });
            merge(&contours, &[], |result| {
                assert_eq!(result.point_count(), 3);
                assert_eq!(result.edge_count(), 3);
                assert_eq!(coverage(result, 2, 0, 0), [(1, R)]);
                assert_eq!(coverage(result, 0, 1, 0), [(0, F)]);
                assert_eq!(coverage(result, 1, 2, 0), [(0, F), (2, R)]);
                assert_eq!(
                    point_sources(result, 2),
                    [
                        (0, PointPosition::End),
                        (1, PointPosition::End),
                        (2, PointPosition::Start)
                    ]
                );
            });
        },
    );
}

#[test]
fn adjacency_follows_each_primitive_occurrence_and_explicit_closure() {
    fragments(
        [
            line([0, 1, 0], [0, 0], [3, 0]),
            line([0, 1, 0], [3, 0], [0, 0]),
            line([1, 0, 0], [0, 0], [0, 2]),
        ],
        |fragments| {
            for closure in [ContourClosure::Open, ContourClosure::Closed] {
                let contours = [
                    ContourInput {
                        fragments: &fragments[..2],
                        closure,
                    },
                    ContourInput {
                        fragments: &fragments[2..],
                        closure: ContourClosure::Open,
                    },
                ];
                merge(&contours, &[], |result| {
                    assert_eq!(result.point_count(), 3);
                    assert_eq!(result.edge_count(), 2);
                    assert_eq!(result.source_count(), 3);
                    assert_eq!(result.contour_closure(0), Some(closure));
                    assert_eq!(result.contour_closure(1), Some(ContourClosure::Open));
                    let a = result.source(0).unwrap();
                    let b = result.source(1).unwrap();
                    let c = result.source(2).unwrap();
                    let wrap = closure == ContourClosure::Closed;
                    assert_eq!((a.previous(), a.next()), (wrap.then_some(1), Some(1)));
                    assert_eq!((b.previous(), b.next()), (Some(0), wrap.then_some(0)));
                    assert_eq!((c.previous(), c.next()), (None, None));
                    assert_eq!(
                        (
                            a.contour(),
                            a.fragment_index(),
                            a.endpoints(),
                            a.direction()
                        ),
                        (0, 0, [0, 2], F)
                    );
                    assert_eq!(
                        (
                            b.contour(),
                            b.fragment_index(),
                            b.endpoints(),
                            b.direction()
                        ),
                        (0, 1, [2, 0], R)
                    );
                    assert_eq!((c.contour(), c.fragment_index()), (1, 0));
                    assert_eq!(
                        point_sources(result, 0),
                        [
                            (0, PointPosition::Start),
                            (1, PointPosition::End),
                            (2, PointPosition::Start)
                        ]
                    );
                    assert_eq!(coverage(result, 0, 2, 0), [(0, F), (1, R)]);
                });
            }
        },
    );
}

#[test]
fn only_submitted_different_carrier_crossings_are_registered() {
    fragments(
        [
            line([0, 1, 0], [0, 0], [4, 0]),
            line([1, 0, -2], [2, -1], [2, 1]),
        ],
        |fragments| {
            merge(&each_open(&fragments), &[], |result| {
                assert_eq!(result.point_count(), 4);
                assert_eq!(result.edge_count(), 2);
                assert_eq!(coverage(result, 0, 3, 0), [(0, F)]);
                assert_eq!(coverage(result, 1, 2, 1), [(1, F)]);
            });
        },
    );
}

#[test]
fn empty_input_invalid_pairs_and_connections_keep_distinct_outcomes() {
    merge(&[], &[], |result| {
        assert_eq!(
            (
                result.point_count(),
                result.edge_count(),
                result.source_count()
            ),
            (0, 0, 0)
        )
    });
    let must_fail = |_: &EventMerge<'_, '_, '_, '_, '_>| panic!("错误输入不得返回成功结果");
    let token = CancellationToken::empty();
    let invalid = ErrorCode::InternalInvariantViolation;

    let empty = [ContourInput {
        fragments: &[],
        closure: ContourClosure::Open,
    }];
    assert_eq!(
        run(&empty, &[], Limits::default(), token, must_fail)
            .unwrap_err()
            .code,
        ErrorCode::ContractMismatch
    );
    fragments(
        [
            line([0, 1, 0], [0, 0], [3, 0]),
            line([0, 1, 0], [2, 0], [4, 0]),
        ],
        |fragments| {
            let open = each_open(&fragments);
            for pair in [[0, 0], [0, 2]] {
                assert_eq!(
                    run(&open, &[pair], Limits::default(), token, must_fail)
                        .unwrap_err()
                        .code,
                    invalid
                );
            }
            for (ends, closure) in [(1, ContourClosure::Closed), (2, ContourClosure::Open)] {
                let inputs = [ContourInput {
                    fragments: &fragments[..ends],
                    closure,
                }];
                assert_eq!(
                    run(&inputs, &[], Limits::default(), token, must_fail)
                        .unwrap_err()
                        .code,
                    ErrorCode::ContractMismatch
                );
            }
        },
    );
}

#[test]
fn capacity_and_cancellation_never_deliver_partial_result() {
    fragments(
        [
            line([0, 1, 0], [0, 0], [4, 0]),
            line([1, 0, -2], [2, -1], [2, 1]),
        ],
        |fragments| {
            let open = each_open(&fragments);
            let pairs = [[0, 1]];
            let token = CancellationToken::empty();
            let must_fail = |_: &EventMerge<'_, '_, '_, '_, '_>| panic!("失败不得返回半成品");
            for limits in [
                Limits {
                    amplitudes: Some(0),
                    ..Limits::default()
                },
                Limits {
                    point_records: Some(5),
                    ..Limits::default()
                },
                Limits {
                    edge_records: Some(3),
                    ..Limits::default()
                },
            ] {
                assert_eq!(
                    run(&open, &pairs, limits, token, must_fail)
                        .unwrap_err()
                        .code,
                    ErrorCode::RepresentationCapacityExceeded
                );
            }
            assert_eq!(
                run(
                    &open,
                    &pairs,
                    Limits {
                        work: Some(0),
                        ..Limits::default()
                    },
                    token,
                    must_fail
                )
                .unwrap_err()
                .code,
                ErrorCode::InternalInvariantViolation,
            );
            let cancel = CancellationState::new();
            cancel.request_cancel();
            assert_eq!(
                run(
                    &open,
                    &[[0, 0]],
                    Limits {
                        work: Some(0),
                        ..Limits::default()
                    },
                    cancel.token(),
                    must_fail
                )
                .unwrap_err()
                .code,
                ErrorCode::Cancelled,
            );
            merge(&open, &pairs, |result| {
                assert_eq!(result.point_count(), 5);
                assert_eq!(result.edge_count(), 4);
            });
        },
    );
}

#[test]
fn validates_an_unpaired_source_and_refuses_size_overflow() {
    fragments([line([0, 1, 0], [0, 0], [2, 1])], |fragments| {
        let error = run(
            &each_open(&fragments),
            &[],
            Limits::default(),
            CancellationToken::empty(),
            |_| panic!("无候选对也须核实真实载体与全部端点"),
        )
        .unwrap_err();
        assert_eq!(error.code, ErrorCode::InternalInvariantViolation);
    });
    assert_eq!(
        event_merge_capacity(usize::MAX, 0, 12, 12)
            .err()
            .unwrap()
            .code,
        ErrorCode::RepresentationCapacityExceeded,
    );
}
