use super::{
    TOKEN,
    overlap_support::{
        assert_point,
        segment::{Scalar, q, r},
        with_points,
    },
    slots, view, with_circle, work,
};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::{
    ArcDirection::{Clockwise, Counterclockwise},
    ArcMidpoint, PointInput, QualifiedFragment, arc_midpoint, verify_arc_midpoint,
    verify_arc_ratio_point,
};
use cosmos_numeric::{FieldStorage, create_rational_from_i128, quadratic_comparison_capacity};

fn result(source: QualifiedFragment<'_, '_, '_>, expected: Option<[Scalar; 2]>) {
    let mut words = work([12; 93], 12);
    let mut scratch = FieldStorage::from_buffer(&mut words, [12; 93], 12).unwrap();
    let mut verifier_words = work([12; 96], 12);
    let mut verifier = FieldStorage::from_buffer(&mut verifier_words, [12; 96], 12).unwrap();
    let cap = quadratic_comparison_capacity(32).unwrap();
    let mut comparison = vec![0; cap.amplitude_layout().capacity()];
    let mut out = [[[[93; 8]; 2]; 2]; 2];
    let answer = arc_midpoint(
        source,
        slots(&mut out),
        &mut scratch,
        &mut verifier,
        (&mut comparison, &cap),
        TOKEN,
    )
    .unwrap();
    match (answer, expected) {
        (ArcMidpoint::InDomain(value), Some(expected)) => {
            let [x, y] = view(&value);
            let candidate = PointInput { x: &x, y: &y };
            assert_point(candidate, expected);
            assert!(
                verify_arc_midpoint(
                    source,
                    candidate,
                    &mut verifier,
                    (&mut comparison, &cap),
                    TOKEN
                )
                .unwrap()
            );
        }
        (ArcMidpoint::OutsideDomain, None) => assert_eq!(out, [[[[93; 8]; 2]; 2]; 2]),
        _ => panic!("中点准入分类错误"),
    }
}

#[test]
fn midpoint_and_half_ratio_use_distinct_related_root_masks() {
    let large = q((0, 1), true, (49, 50));
    let small = q((0, 1), false, (1, 50));
    let middle = q((0, 1), true, (1, 2));
    with_points(
        [large, small, small, large, middle, middle, r(0, 1), r(0, 1)],
        |[start, end, ..]| {
            with_circle([start, end], Counterclockwise, [0, 0, 1], |source| {
                let mut construction = work([8; 93], 8);
                let mut check = work([8; 96], 8);
                let mut ratio_work = work([8; 144], 8);
                let mut construction =
                    FieldStorage::from_buffer(&mut construction, [8; 93], 8).unwrap();
                let mut check = FieldStorage::from_buffer(&mut check, [8; 96], 8).unwrap();
                let mut ratio_work =
                    FieldStorage::from_buffer(&mut ratio_work, [8; 144], 8).unwrap();
                let cap = quadratic_comparison_capacity(16).unwrap();
                let mut compare = vec![0; cap.amplitude_layout().capacity()];
                let mut out = [[[[0; 4]; 2]; 2]; 2];
                let ArcMidpoint::InDomain(midpoint) = arc_midpoint(
                    source,
                    slots(&mut out),
                    &mut construction,
                    &mut check,
                    (&mut compare, &cap),
                    TOKEN,
                )
                .unwrap() else {
                    panic!("同域端点的该中点应可表达");
                };
                let [x, y] = view(&midpoint);
                let point = PointInput { x: &x, y: &y };
                assert_point(point, [middle, middle]);
                let half = create_rational_from_i128(1, 2).unwrap();
                // 终点和中点使用不同掩码。复用相位输入槽时若残留终点项，平方相位会偏离。
                assert!(
                    verify_arc_ratio_point(
                        source,
                        point,
                        &half.as_ref(TOKEN).unwrap(),
                        &mut ratio_work,
                        [&mut [0; 1], &mut [0; 1]],
                        (&mut compare, &cap),
                        TOKEN,
                    )
                    .unwrap()
                );
            });
        },
    );
}

#[test]
fn rational_product_enters_new_domain_and_respects_long_arc_reversal() {
    let z = r(0, 1);
    let one = r(1, 1);
    with_points(
        [one, z, z, one, q((0, 1), true, (3, 4)), r(1, 2), z, z],
        |[p, q, wrong, _]| {
            for (direction, positive) in [(Counterclockwise, true), (Clockwise, false)] {
                with_circle([p, q], direction, [0, 0, 1], |source| {
                    let root = super::overlap_support::segment::q((0, 1), positive, (1, 2));
                    result(source, Some([root, root]));
                    result(source.reversed(), Some([root, root]));
                    if positive {
                        let mut words = work([8; 96], 8);
                        let mut storage =
                            FieldStorage::from_buffer(&mut words, [8; 96], 8).unwrap();
                        let cap = quadratic_comparison_capacity(16).unwrap();
                        let mut comparison = vec![0; cap.amplitude_layout().capacity()];
                        assert!(
                            !verify_arc_midpoint(
                                source,
                                wrong,
                                &mut storage,
                                (&mut comparison, &cap),
                                TOKEN
                            )
                            .unwrap()
                        );
                    }
                });
            }
        },
    );
}

#[test]
fn semicircle_and_zero_horizontal_square_handle_directed_antipodes() {
    let z = r(0, 1);
    let a = q((2, 1), true, (1, 2));
    let b = q((-1, 1), true, (1, 2));
    let c = q((2, 1), false, (1, 2));
    let d = q((-1, 1), false, (1, 2));
    with_points([a, b, c, d, z, z, z, z], |[x, y, ..]| {
        for (direction, want) in [(Counterclockwise, [c, b]), (Clockwise, [a, d])] {
            with_circle([x, y], direction, [2, -1, 1], |source| {
                result(source, Some(want))
            });
        }
    });
    let a = q((0, 1), true, (3, 4));
    let b = q((0, 1), false, (3, 4));
    let half = r(1, 2);
    with_points([a, half, b, half, z, z, z, z], |[x, y, ..]| {
        for (direction, expected) in [(Counterclockwise, r(1, 1)), (Clockwise, r(-1, 1))] {
            with_circle([x, y], direction, [0, 0, 1], |source| {
                result(source, Some([z, expected]))
            });
        }
    });
}

#[test]
fn nonrational_product_opens_only_in_its_valid_field() {
    let z = r(0, 1);
    let root = q((0, 1), true, (3, 4));
    let root_half = q((0, 1), true, (1, 2));
    with_points(
        [
            r(1, 1),
            z,
            r(1, 2),
            root,
            root,
            r(1, 2),
            root_half,
            root_half,
        ],
        |[one, sixty, thirty, forty_five]| {
            with_circle([one, sixty], Counterclockwise, [0, 0, 1], |source| {
                result(source, Some([root, r(1, 2)]))
            });
            with_circle([one, thirty], Counterclockwise, [0, 0, 1], |source| {
                result(source, None)
            });
            with_circle([forty_five, sixty], Counterclockwise, [0, 0, 1], |source| {
                result(source, None)
            });
        },
    );
    // M 由有理圆参数 t=2+√2 取得，终点为 M²，且所取开弧包含横坐标为负的 M。
    with_points(
        [
            r(1, 1),
            z,
            q((-15, 289), true, (18432, 83521)),
            q((-8, 289), false, (64800, 83521)),
            z,
            z,
            z,
            z,
        ],
        |[one, end, ..]| {
            with_circle([one, end], Counterclockwise, [0, 0, 1], |source| {
                result(
                    source,
                    Some([q((-3, 17), false, (128, 289)), q((12, 17), false, (8, 289))]),
                );
            });
        },
    );
}

#[test]
fn midpoint_capacity_and_cancellation_are_errors() {
    let z = r(0, 1);
    let one = r(1, 1);
    with_points([one, z, z, one, z, z, z, z], |[x, y, ..]| {
        with_circle([x, y], Counterclockwise, [0, 0, 1], |source| {
            let mut words = work([0; 93], 0);
            let mut scratch = FieldStorage::from_buffer(&mut words, [0; 93], 0).unwrap();
            let mut verifier = FieldStorage::from_buffer(&mut [], [0; 96], 0).unwrap();
            let cap = quadratic_comparison_capacity(4).unwrap();
            let mut out = [[[[71; 1]; 2]; 2]; 2];
            let state = CancellationState::new();
            state.request_cancel();
            for (token, expected) in [
                (TOKEN, ErrorCode::RepresentationCapacityExceeded),
                (state.token(), ErrorCode::Cancelled),
            ] {
                assert_eq!(
                    arc_midpoint(
                        source,
                        slots(&mut out),
                        &mut scratch,
                        &mut verifier,
                        (&mut [], &cap),
                        token
                    )
                    .err()
                    .unwrap()
                    .code,
                    expected
                );
            }
            assert_eq!(out, [[[[71; 1]; 2]; 2]; 2]);
        })
    });
}
