#[allow(dead_code)]
mod arrangement_components_fixture;
mod arrangement_faces_fixture;
#[allow(dead_code)]
mod canonical_support_fixture;
#[allow(dead_code)]
mod event_merge_support;
#[allow(dead_code)]
mod fragment_candidates_support;

use arrangement_components_fixture::{TOKEN, complete};
use arrangement_faces_fixture::{read_probe, retry_faces, with_faces};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::{
    ArcDirection::Counterclockwise as CCW, ArrangementComponents, SourceDirection,
};
use cosmos_numeric::{IntegerSign, QuadraticBranch, RationalRef};
use event_merge_support::{arc, each_open, fragments, line, line_points, r};

#[test]
fn nested_circles_group_annulus_boundaries_at_an_irrational_hit() {
    fragments(
        [
            arc([0, 0, 25], [3, 4], [-3, 4], CCW),
            arc([0, 0, 25], [-3, 4], [3, 4], CCW),
            arc([1, 0, 2], [2, 1], [0, 1], CCW),
            arc([1, 0, 2], [0, 1], [2, 1], CCW),
        ],
        |input| {
            complete(&each_open(&input), |skeleton| {
                with_faces(skeleton, 16, false, TOKEN, |faces| {
                    assert_eq!(faces.face_count(), 3);
                    let [outer, inner]: [_; 2] = skeleton.components().try_into().unwrap();
                    let outer_inside = other(skeleton, outer.exterior_cycle);
                    let inner_inside = other(skeleton, inner.exterior_cycle);
                    let annulus = faces.cycle_face(outer_inside).unwrap();
                    assert_eq!(faces.cycle_face(inner.exterior_cycle), Some(annulus));
                    assert_ne!(annulus, faces.unbounded_face());
                    assert_ne!(faces.cycle_face(inner_inside), Some(annulus));
                    assert_ne!(faces.cycle_face(inner_inside), Some(faces.unbounded_face()));
                    let mut borders = faces.face_boundaries(annulus).unwrap().collect::<Vec<_>>();
                    borders.sort_unstable();
                    let mut expected = [inner.exterior_cycle, outer_inside];
                    expected.sort_unstable();
                    assert_eq!(borders, expected);
                    assert_eq!(
                        faces.face_boundaries(0).unwrap().collect::<Vec<_>>(),
                        [outer.exterior_cycle]
                    );
                    assert!(read_probe(faces, 0).hit.is_none());
                    let probe = read_probe(faces, 1);
                    let hit = probe.hit.as_ref().unwrap();
                    assert_eq!((hit.target_component, hit.target_cycle), (0, outer_inside));
                    let [lower, upper] = probe.x_bounds.each_ref().map(rational_parts);
                    let west = rational_parts(&probe.start[0]);
                    assert!(lower.0 * west.1 < west.0 * lower.1);
                    assert!(west.0 < 0);
                    // 西向横坐标在 1−√2 左侧，矩形右界在其右侧。
                    assert!((west.1 - west.0).pow(2) > 2 * west.1.pow(2));
                    assert!(upper.0 >= upper.1 || (upper.1 - upper.0).pow(2) < 2 * upper.1.pow(2));
                    assert_irrational(assert_circle_hit(&probe, 25, QuadraticBranch::Negative));
                    assert_eq!(
                        faces.half_edge_faces(hit.arrival_half),
                        Some([annulus, faces.unbounded_face()])
                    );
                })
                .unwrap();
            })
        },
    );
}

#[test]
fn complementary_circle_root_is_excluded_and_arrival_uses_the_correct_dart() {
    for (ends, negative) in [([[-3, 4], [-5, 0]], true), ([[5, 0], [3, 4]], false)] {
        fragments(
            [
                arc([0, 0, 25], ends[0], ends[1], CCW),
                line([1, 0, -8], [8, 2], [8, 3]),
            ],
            |input| {
                complete(&each_open(&input), |skeleton| {
                    with_faces(skeleton, 16, false, TOKEN, |faces| {
                        assert_eq!(faces.face_count(), 1);
                        let probe = read_probe(faces, 1);
                        let branch = if negative {
                            QuadraticBranch::Negative
                        } else {
                            QuadraticBranch::Positive
                        };
                        assert_circle_hit(&probe, 25, branch);
                        let hit = probe.hit.as_ref().unwrap();
                        let direction = if negative {
                            SourceDirection::Forward
                        } else {
                            SourceDirection::Reverse
                        };
                        assert_eq!(
                            skeleton.half_edge(hit.arrival_half).unwrap().direction,
                            direction
                        );
                        assert_eq!(
                            skeleton.sources(hit.arrival_half).unwrap().next(),
                            Some((0, direction))
                        );
                        assert_eq!(faces.half_edge_faces(hit.arrival_half), Some([0, 0]));
                    })
                    .unwrap();
                })
            },
        );
    }
}

#[test]
fn arc_cap_preserves_its_interior_y_extremum_and_picks_the_nearer_of_two_roots() {
    fragments(
        [
            arc([0, 0, 25], [3, 4], [-3, 4], CCW),
            line_points(
                [(1, 1), (0, 1), (-8, 1)],
                [r(8, 1), r(9, 2)],
                [r(8, 1), r(7, 1)],
            ),
        ],
        |input| {
            complete(&each_open(&input), |skeleton| {
                with_faces(skeleton, 8, false, TOKEN, |faces| {
                    let probe = read_probe(faces, 1);
                    let (n, d) = rational_parts(&probe.start[1]);
                    assert!(4 * d < n && n < 5 * d);
                    assert_circle_hit(&probe, 25, QuadraticBranch::Positive);
                    let hit = probe.hit.as_ref().unwrap();
                    assert_eq!(hit.target_component, 0);
                    assert_eq!(
                        skeleton.sources(hit.arrival_half).unwrap().next(),
                        Some((0, SourceDirection::Reverse))
                    );
                })
                .unwrap();
            })
        },
    );
}

#[test]
fn nearest_actual_line_wins_over_a_farther_line_and_a_nearer_extension() {
    fragments(
        [
            line([1, 0, 1], [-1, -12], [-1, 10]),
            line([1, 0, 0], [0, -10], [0, 10]),
            line([1, 0, -1], [1, 4], [1, 8]),
            line([1, 0, -3], [3, -1], [3, 1]),
        ],
        |input| {
            complete(&each_open(&input), |skeleton| {
                with_faces(skeleton, 16, false, TOKEN, |faces| {
                    let hit = read_probe(faces, 3).hit.unwrap();
                    assert_eq!(hit.target_component, 1);
                    let (x, b) = hit.x_parts();
                    assert!(b.is_none());
                    assert_eq!(rational_parts(x), (0, 1));
                    assert_eq!(
                        skeleton.sources(hit.arrival_half).unwrap().next(),
                        Some((1, SourceDirection::Reverse))
                    );
                    assert_eq!(faces.face_count(), 1);
                    assert_eq!(faces.face_boundaries(0).unwrap().count(), 4);
                })
                .unwrap();
            })
        },
    );
}

#[test]
fn close_parallel_support_requires_refinement_and_low_permission_fails() {
    let x = r(1, 512);
    fragments(
        [
            line([1, 0, 0], [0, -10], [0, 10]),
            line_points([(1, 1), (0, 1), (-1, 512)], [x, r(-1, 1)], [x, r(1, 1)]),
        ],
        |input| {
            complete(&each_open(&input), |skeleton| {
                retry_faces(skeleton, |faces, workspace| {
                    assert_eq!(faces.face_count(), 1);
                    let outer = faces.probe(0, workspace, TOKEN).unwrap().unwrap();
                    let inner = faces.probe(1, workspace, TOKEN).unwrap().unwrap();
                    assert_eq!(outer.refinement_bits, 0);
                    assert!(inner.refinement_bits > 8);
                    let hit = inner.hit.unwrap();
                    assert_eq!(hit.target_component, 0);
                    assert_eq!(rational_parts(hit.x_parts().0), (0, 1));
                });
            })
        },
    );
}

#[test]
fn empty_short_workspace_and_cancelled_entries_complete_with_their_own_status() {
    complete(&[], |skeleton| {
        with_faces(skeleton, u64::MAX, false, TOKEN, |faces| {
            assert_eq!(faces.face_count(), 1);
            assert_eq!(
                faces
                    .face_boundaries(faces.unbounded_face())
                    .unwrap()
                    .count(),
                0
            );
            assert!(faces.face_boundaries(1).is_none());
            assert!(faces.probe(0, &mut [], TOKEN).unwrap().is_none());
            assert_eq!(faces.cycle_face(0), None);
            assert_eq!(faces.half_edge_faces(0), None);
        })
        .unwrap();
    });
    fragments([line([0, 1, 0], [-2, 0], [2, 0])], |input| {
        complete(&each_open(&input), |skeleton| {
            let short = with_faces(skeleton, 0, true, TOKEN, |_| panic!("短暂存不得交付面"));
            assert_eq!(
                short.unwrap_err().code,
                ErrorCode::InternalInvariantViolation
            );
            let cancellation = CancellationState::new();
            let token = cancellation.token();
            cancellation.request_cancel();
            let stopped = with_faces(skeleton, 0, false, token, |_| panic!("取消不得交付面"));
            assert_eq!(stopped.unwrap_err().code, ErrorCode::Cancelled);
            with_faces(skeleton, 0, false, TOKEN, |faces| {
                assert_eq!(faces.face_count(), 1);
                let short = faces.probe(0, &mut [], TOKEN).err().unwrap();
                assert_eq!(short.code, ErrorCode::InternalInvariantViolation);
                let stopped = faces.probe(0, &mut [], token).err().unwrap();
                assert_eq!(stopped.code, ErrorCode::Cancelled);
                let probe = read_probe(faces, 0);
                assert_ne!(
                    rational_parts(&probe.start[1]).0,
                    0,
                    "必须避开水平载体和端点"
                );
                assert!(probe.hit.is_none());
            })
            .unwrap();
        })
    });
}

fn other(skeleton: &ArrangementComponents<'_, '_, '_, '_>, cycle: usize) -> usize {
    skeleton
        .half_edge(skeleton.boundary_cycle(cycle).unwrap().next().unwrap())
        .unwrap()
        .right_cycle
}

fn assert_circle_hit<'a, 'o>(
    probe: &'a cosmos_intersection::FaceProbeEvidence<'o>,
    rho: i128,
    expected: QuadraticBranch,
) -> &'a RationalRef<'o, 'o> {
    let (h, b) = probe.hit.as_ref().unwrap().x_parts();
    let (branch, b) = b.unwrap();
    assert!(matches!(
        (branch, expected),
        (QuadraticBranch::Negative, QuadraticBranch::Negative)
            | (QuadraticBranch::Positive, QuadraticBranch::Positive)
    ));
    assert_eq!(rational_parts(h), (0, 1));
    let (n, d) = rational_parts(&probe.start[1]);
    let (bn, bd) = rational_parts(b);
    assert!(bn > 0);
    assert_eq!(bn * d * d, bd * (rho * d * d - n * n));
    b
}

fn assert_irrational(b: &RationalRef<'_, '_>) {
    let (s, r, c) = cosmos_numeric::rational_square_capacity(b).unwrap();
    let classified = cosmos_numeric::classify_rational_square(
        b,
        &mut vec![0; s.limb_capacity()],
        &mut vec![0; r.limb_capacity()],
        &mut vec![0; c.limb_capacity()],
        &s,
        &r,
        &c,
        TOKEN,
    )
    .unwrap();
    assert!(matches!(
        classified,
        cosmos_numeric::SquareClassification::NonSquare
    ));
}

fn rational_parts(n: &RationalRef<'_, '_>) -> (i128, i128) {
    let magnitude = |limbs: &[u32]| {
        assert!(limbs.len() < 4);
        limbs
            .iter()
            .rev()
            .fold(0i128, |n, &next| (n << 32) | i128::from(next))
    };
    let numerator = magnitude(n.numerator().magnitude().limbs());
    let signed = if matches!(n.numerator().sign(), IntegerSign::Negative) {
        -numerator
    } else {
        numerator
    };
    (signed, magnitude(n.denominator().limbs()))
}
