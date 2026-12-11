#[allow(dead_code)]
mod event_merge_support;
#[allow(dead_code)]
mod fragment_candidates_support;
mod canonical_support_fixture;

use ArcDirection::{Clockwise as CW, Counterclockwise as CCW};
use SourceDirection::{Forward, Reverse};
use canonical_support_fixture::{assert_coverage, assert_exact, support, with_complete, with_support};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::*;
use core::cmp::Ordering;
use event_merge_support::{arc, each_open, fragments, line, p, r, overlap::segment::q};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn retraced_closed_wire_and_changing_sources_have_one_geometric_edge() {
    fragments([
        line([0, 1, 0], [0, 0], [6, 0]),
        line([0, 1, 0], [6, 0], [0, 0]),
        line([0, -7, 0], [2, 0], [4, 0]),
        line([0, 9, 0], [0, 0], [6, 0]),
    ], |input| {
        let contours = [
            ContourInput { fragments: &input[..2], closure: ContourClosure::Closed },
            ContourInput { fragments: &input[2..3], closure: ContourClosure::Open },
        ];
        with_complete(&contours, |complete| {
            assert_eq!(complete.canonical_support_capacity().unwrap().anchor_amplitudes_layout().capacity(), 0);
            with_support(complete, false, TOKEN, |result| {
                assert_coverage(result);
                assert_eq!((result.point_count(), result.edge_count()), (2, 1));
                assert_eq!(result.edge(0).unwrap().endpoints, [0, 1]);
                assert_eq!(result.events().source(0).unwrap().previous(), Some(1));
                assert_eq!(result.events().source(1).unwrap().next(), Some(0));
                let mut pieces = result.subintervals(0).unwrap();
                for (i, [start, end]) in [[0, 2], [2, 4], [4, 6]].into_iter().enumerate() {
                    let piece = pieces.next().unwrap();
                    let [actual_start, actual_end] = piece.endpoints();
                    assert_exact(actual_start, p([start, 0]));
                    assert_exact(actual_end, p([end, 0]));
                    let mut actual: Vec<_> = piece.sources().collect();
                    actual.sort_unstable_by_key(|(source, _)| *source);
                    let mut expected = vec![(0, Forward), (1, Reverse)];
                    if i == 1 {
                        expected.push((2, Forward));
                    }
                    assert_eq!(actual, expected);
                }
                assert!(pieces.next().is_none());
                let single = [input[3]];
                support(&each_open(&single), |other| {
                    let mut work = vec![0; result.comparison_layout(other).unwrap().capacity()];
                    assert_eq!(result.compare_geometry(other, &mut work, TOKEN).unwrap(), Ordering::Equal);
                });
            }).unwrap();
        });
    });
}

#[test]
fn t_junction_survives_and_collinear_cut_remains_only_in_provenance() {
    fragments([
        line([0, 1, 0], [-3, 0], [-1, 0]),
        line([0, 1, 0], [3, 0], [-1, 0]),
        line([1, 0, 0], [0, 2], [0, 0]),
    ], |input| {
        support(&each_open(&input), |result| {
            assert_coverage(result);
            assert_eq!((result.point_count(), result.edge_count()), (4, 3));
            for (index, point) in [[-3, 0], [0, 0], [0, 2], [3, 0]].into_iter().enumerate() {
                assert_exact(result.point(index).unwrap(), p(point));
            }
            for (index, endpoints) in [[0, 1], [1, 2], [1, 3]].into_iter().enumerate() {
                let edge = result.edge(index).unwrap();
                assert!(matches!(edge.carrier, CanonicalCarrier::Line(_)));
                assert_eq!(edge.endpoints, endpoints);
            }

            let expected: [&[_]; 3] = [
                &[([-3, 0], [-1, 0], 0, Forward), ([-1, 0], [0, 0], 1, Reverse)],
                &[([0, 0], [0, 2], 2, Reverse)],
                &[([0, 0], [3, 0], 1, Reverse)],
            ];
            for (edge, expected) in expected.into_iter().enumerate() {
                let mut pieces = result.subintervals(edge).unwrap();
                for &(start, end, source, direction) in expected {
                    let piece = pieces.next().unwrap();
                    let [actual_start, actual_end] = piece.endpoints();
                    assert_exact(actual_start, p(start));
                    assert_exact(actual_end, p(end));
                    assert_eq!(piece.sources().collect::<Vec<_>>(), [(source, direction)]);
                }
                assert!(pieces.next().is_none());
            }
        });
    });
}

#[test]
fn two_anchors_in_one_atom_preserve_interval_provenance() {
    fragments([
        arc([0, 0, 25], [4, 3], [3, 4], CCW),
        arc([0, 0, 25], [3, 4], [4, 3], CCW),
        arc([0, 0, 25], [-5, 0], [5, 0], CW),
        arc([0, 0, 25], [5, 0], [-5, 0], CW),
    ], |input| {
        let originals = [input[0], input[1]];
        support(&each_open(&originals), |result| {
            assert_coverage(result);
            assert_eq!((result.point_count(), result.edge_count()), (2, 2));
            assert_exact(result.point(0).unwrap(), p([-5, 0]));
            assert_exact(result.point(1).unwrap(), p([5, 0]));
            assert_eq!(result.edge(0).unwrap().endpoints, [0, 1]);
            assert_eq!(result.edge(1).unwrap().endpoints, [1, 0]);
            let lower = result.subintervals(0).unwrap().collect::<Vec<_>>();
            assert_eq!(lower.len(), 1);
            assert_eq!(lower[0].sources().collect::<Vec<_>>(), [(1, Forward)]);
            let upper = result.subintervals(1).unwrap().collect::<Vec<_>>();
            assert_eq!(upper.len(), 3);
            let expected = [[5, 0], [4, 3], [3, 4], [-5, 0]];
            for (i, source) in [1, 0, 1].into_iter().enumerate() {
                let [a, b] = upper[i].endpoints();
                assert_exact(a, p(expected[i]));
                assert_exact(b, p(expected[i + 1]));
                assert_eq!(upper[i].sources().collect::<Vec<_>>(), [(source, Forward)]);
            }
            assert_eq!(lower[0].event_edge(), upper[0].event_edge());
            assert_eq!(lower[0].event_edge(), upper[2].event_edge());
            let reversed = [input[3], input[2], input[2]];
            support(&each_open(&reversed), |other| {
                assert_coverage(other);
                let mut work = vec![0; result.comparison_layout(other).unwrap().capacity()];
                assert_eq!(result.compare_geometry(other, &mut work, TOKEN).unwrap(), Ordering::Equal);
            });
        });
    });
}

#[test]
fn translated_non_square_full_circle_and_existing_tangent_anchor() {
    fragments([
        arc([2, -3, 2], [3, -2], [1, -2], CCW),
        arc([2, -3, 2], [1, -2], [3, -2], CCW),
    ], |input| {
        support(&each_open(&input), |result| {
            assert_coverage(result);
            assert_eq!((result.point_count(), result.edge_count()), (2, 2));
            for (i, positive) in [false, true].into_iter().enumerate() {
                assert_exact(result.point(i).unwrap(), [q((2, 1), positive, (2, 1)), r(-3, 1)]);
            }
        });
    });
    fragments([
        arc([0, 0, 25], [4, 3], [3, 4], CCW),
        line([1, 0, -5], [5, -1], [5, 1]),
        arc([0, 0, 25], [3, 4], [4, 3], CCW),
    ], |input| {
        support(&each_open(&input), |result| {
            assert_coverage(result);
            assert_eq!((result.point_count(), result.edge_count()), (4, 4));
            for (i, point) in [[-5, 0], [5, -1], [5, 0], [5, 1]].into_iter().enumerate() {
                assert_exact(result.point(i).unwrap(), p(point));
            }
            for (i, endpoints) in [[1, 2], [2, 3], [0, 2], [2, 0]].into_iter().enumerate() {
                assert_eq!(result.edge(i).unwrap().endpoints, endpoints);
            }
        });
    });
}

#[test]
fn partial_circle_drops_ordinary_axis_cut_and_keeps_tangent_carrier_change() {
    fragments([
        arc([0, 0, 25], [0, -5], [5, 0], CCW),
        arc([0, 0, 25], [5, 0], [0, 5], CCW),
        line([0, 1, 5], [-2, -5], [0, -5]),
    ], |input| {
        support(&each_open(&input), |result| {
            assert_coverage(result);
            assert_eq!((result.point_count(), result.edge_count()), (3, 2));
            for (i, point) in [[-2, -5], [0, -5], [0, 5]].into_iter().enumerate() {
                assert_exact(result.point(i).unwrap(), p(point));
            }
            assert_eq!(result.edge(0).unwrap().endpoints, [0, 1]);
            assert_eq!(result.edge(1).unwrap().endpoints, [1, 2]);
            assert_eq!(result.subintervals(1).unwrap().count(), 2);
        });
    });
}

#[test]
fn complete_arc_key_distinguishes_interval_and_carrier() {
    fragments([
        arc([0, 0, 25], [3, 4], [-3, 4], CCW),
        arc([0, 0, 25], [3, 4], [-3, 4], CW),
        arc([0, 8, 25], [3, 4], [-3, 4], CCW),
        arc([0, 0, 25], [-3, 4], [3, 4], CW),
    ], |input| {
        let original = [input[0]];
        support(&each_open(&original), |result| {
            for (i, expected) in [(1, Ordering::Greater), (2, Ordering::Less), (3, Ordering::Equal)] {
                let comparison = [input[i]];
                support(&each_open(&comparison), |other| {
                    assert_coverage(other);
                    let mut work = vec![0; result.comparison_layout(other).unwrap().capacity()];
                    assert_eq!(result.compare_geometry(other, &mut work, TOKEN).unwrap(), expected);
                    assert_eq!(other.compare_geometry(result, &mut work, TOKEN).unwrap(), expected.reverse());
                });
            }
            let reordered = [input[2], input[3]];
            support(&each_open(&reordered), |result| {
                assert_coverage(result);
                assert_eq!((result.point_count(), result.edge_count()), (2, 2));
                for (i, k) in [0, 8].into_iter().enumerate() {
                    let edge = result.edge(i).unwrap();
                    let CanonicalCarrier::Circle(circle) = edge.carrier else { panic!() };
                    event_merge_support::overlap::segment::common::assert_small(circle.k, k, 1);
                    assert_eq!(edge.endpoints, [1, 0]);
                }
            });
        });
    });
}

#[test]
fn empty_short_workspace_and_pre_cancelled_calls() {
    with_complete(&[], |complete| {
        let error = with_support(complete, true, TOKEN, |_| unreachable!()).unwrap_err();
        assert_eq!(error.code, ErrorCode::InternalInvariantViolation);
        let state = CancellationState::new();
        state.request_cancel();
        let error = with_support(complete, true, state.token(), |_| unreachable!()).unwrap_err();
        assert_eq!(error.code, ErrorCode::Cancelled);
        with_support(complete, false, TOKEN, |result| {
            assert_coverage(result);
            assert_eq!((result.point_count(), result.edge_count()), (0, 0));
            assert!(result.edge(0).is_none());
            assert!(result.point(0).is_none());
            assert!(result.subintervals(0).is_none());
        }).unwrap();
    });
}
