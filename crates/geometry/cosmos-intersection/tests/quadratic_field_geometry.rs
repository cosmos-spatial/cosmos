#[allow(dead_code)]
mod overlap_support;

use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::{
    CanonicalCarrier, ExactCoordinate, PointInput, RationalCircleInput, RationalLineInput,
    RationalSimilarity, SupportPredicates, decompose_point, orientation_three_points,
};
use cosmos_numeric::{
    FieldStorage, IntegerSign, QuadraticRef, RationalSlot, field_integer,
    quadratic_comparison_capacity, same_rational,
};
use core::cmp::Ordering::{Equal, Greater, Less};
use overlap_support::{
    assert_point,
    segment::{q, r},
    with_points,
};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn scratch<const N: usize>(capacity: usize) -> Vec<u32> {
    vec![0x12345678; FieldStorage::<N>::words([capacity; N], capacity).unwrap()]
}

#[test]
fn decomposition_selects_first_root_and_keeps_domain_failure_distinct() {
    let sqrt = |n, positive| q((0, 1), positive, (n, 1));
    with_points(
        [
            sqrt(2, true),
            sqrt(18, false),
            r(0, 1),
            sqrt(2, true),
            sqrt(2, true),
            sqrt(3, false),
            r(-1, 1),
            r(5, 1),
        ],
        |[both, only_y, invalid, rational]| {
            let mut n = [42; 2];
            let mut d = [43; 2];
            let mut buffer = scratch::<1>(2);
            let mut work = FieldStorage::from_buffer(&mut buffer, [2], 2).unwrap();
            let p = decompose_point(
                both,
                RationalSlot {
                    numerator: &mut n,
                    denominator: &mut d,
                },
                &mut work,
                TOKEN,
            )
            .unwrap();
            let neg_three = field_integer(IntegerSign::Negative, &[3], TOKEN).unwrap();
            assert!(
                same_rational(p.radicand().unwrap(), both.x.radicand().unwrap(), TOKEN).unwrap()
            );
            assert!(same_rational(&p.coefficients()[1], &neg_three, TOKEN).unwrap());
            assert_eq!(n, [3, 42]);
            assert_eq!(d, [1, 43]);
            let mut empty = FieldStorage::from_buffer(&mut [], [0], 0).unwrap();
            for (point, with_radical) in [(only_y, true), (rational, false)] {
                let p = decompose_point(
                    point,
                    RationalSlot {
                        numerator: &mut [],
                        denominator: &mut [],
                    },
                    &mut empty,
                    TOKEN,
                )
                .unwrap();
                assert_eq!(p.radicand().is_some(), with_radical);
            }
            for (workspace, code) in [
                (&mut empty, ErrorCode::RepresentationCapacityExceeded),
                (&mut work, ErrorCode::ContractMismatch),
            ] {
                assert_eq!(
                    decompose_point(
                        invalid,
                        RationalSlot {
                            numerator: &mut n,
                            denominator: &mut d
                        },
                        workspace,
                        TOKEN
                    )
                    .err()
                    .unwrap()
                    .code,
                    code
                );
            }
        },
    );
}

#[test]
fn cyclic_orientation_supports_three_distinct_domains_and_true_collinearity() {
    let s = |n| q((0, 1), true, (n, 1));
    let z = r(0, 1);
    let mut buffer = scratch::<30>(8);
    let mut storage = FieldStorage::from_buffer(&mut buffer, [8; 30], 8).unwrap();
    with_points([s(2), z, z, s(3), s(5), s(5), z, z], |[p, q, r, _]| {
        // 两个负根式项之一已严格大于正项 √6。
        for (points, expected) in [
            ([p, q, r], Less),
            ([q, r, p], Less),
            ([r, q, p], Greater),
            ([p, q, q], Equal),
        ] {
            assert_eq!(
                orientation_three_points(points, &mut storage, TOKEN).unwrap(),
                expected
            );
        }
    });
    with_points(
        [s(2), s(8), s(3), s(12), s(5), s(20), z, z],
        |[p, q, r, _]| {
            // 三个点分别在 Q(√2)、Q(√3)、Q(√5)，同时实际满足 y=2x。
            assert_eq!(
                orientation_three_points([p, q, r], &mut storage, TOKEN).unwrap(),
                Equal
            );
        },
    );
}

#[test]
fn ordinary_rational_orientation_uses_only_needed_slots_and_propagates_errors() {
    let [z, one, two] = [r(0, 1), r(1, 1), r(2, 1)];
    let mut widths = [0; 30];
    // 只保留常数系数以及循环点对的五个乘加槽。
    widths[4] = 1;
    widths[12..17].fill(1);
    with_points(
        [
            z,
            z,
            two,
            z,
            one,
            one,
            q((0, 1), true, (2, 1)),
            q((0, 1), true, (3, 1)),
        ],
        |[p, q, r, bad]| {
            let mut buffer = [0; 20];
            let mut storage = FieldStorage::from_buffer(&mut buffer, widths, 1).unwrap();
            assert_eq!(
                orientation_three_points([p, q, r], &mut storage, TOKEN).unwrap(),
                Greater
            );
            let mut empty = FieldStorage::from_buffer(&mut [], [0; 30], 0).unwrap();
            assert_eq!(
                orientation_three_points([p, q, r], &mut empty, TOKEN)
                    .unwrap_err()
                    .code,
                ErrorCode::RepresentationCapacityExceeded
            );
            let cancel = CancellationState::new();
            cancel.request_cancel();
            assert_eq!(
                orientation_three_points([p, q, r], &mut empty, cancel.token())
                    .unwrap_err()
                    .code,
                ErrorCode::Cancelled
            );
            let mut full = scratch::<30>(4);
            let mut storage = FieldStorage::from_buffer(&mut full, [4; 30], 4).unwrap();
            assert_eq!(
                orientation_three_points([p, q, bad], &mut storage, TOKEN)
                    .unwrap_err()
                    .code,
                ErrorCode::ContractMismatch
            );
        },
    );
}

#[test]
fn rational_similarity_images_reenter_exact_carrier_checks() {
    use IntegerSign::{Negative, Positive, Zero};
    let word = |sign, n| field_integer(sign, n, TOKEN).unwrap();
    let [z, one, minus_one, two, ten] = [
        word(Zero, &[]),
        word(Positive, &[1]),
        word(Negative, &[1]),
        word(Positive, &[2]),
        word(Positive, &[10]),
    ];
    let keep = RationalSimilarity::from_matrix(
        [[&one, &minus_one], [&one, &one]],
        [&two, &minus_one],
        TOKEN,
    )
    .unwrap();
    let flip = RationalSimilarity::from_matrix(
        [[&one, &one], [&one, &minus_one]],
        [&two, &minus_one],
        TOKEN,
    )
    .unwrap();
    for (matrix, expected) in [
        ([[&one, &one], [&z, &one]], ErrorCode::ContractMismatch),
        ([[&z, &one], [&z, &one]], ErrorCode::ContractMismatch),
        ([[&one, &z], [&z, &two]], ErrorCode::ContractMismatch),
    ] {
        assert_eq!(
            RationalSimilarity::from_matrix(matrix, [&z, &z], TOKEN)
                .err()
                .unwrap()
                .code,
            expected
        );
    }
    let pos = q((0, 1), true, (2, 1));
    let neg = q((0, 1), false, (8, 1));
    with_points(
        [pos, neg, pos, pos, r(0, 1), r(0, 1), r(0, 1), r(0, 1)],
        |[point, cancels, ..]| {
            let width = 4;
            let mut p = scratch::<6>(width);
            let mut l = scratch::<7>(width);
            let mut c = scratch::<3>(width);
            let mut ps = FieldStorage::from_buffer(&mut p, [width; 6], width).unwrap();
            let mut ls = FieldStorage::from_buffer(&mut l, [width; 7], width).unwrap();
            let mut cs = FieldStorage::from_buffer(&mut c, [width; 3], width).unwrap();
            let line = RationalLineInput {
                a: &two,
                b: &one,
                c: &z,
            };
            let circle = RationalCircleInput {
                h: &z,
                k: &z,
                radius_squared: &ten,
            };
            let cap = quadratic_comparison_capacity(10).unwrap();
            let mut comparison = vec![0; cap.amplitude_layout().capacity()];
            let mut predicates = SupportPredicates::new(&mut comparison, &cap, TOKEN).unwrap();
            for (g, reflected, expected) in [
                (
                    keep,
                    false,
                    [q((2, 1), true, (18, 1)), q((-1, 1), false, (2, 1))],
                ),
                (
                    flip,
                    true,
                    [q((2, 1), false, (2, 1)), q((-1, 1), true, (18, 1))],
                ),
            ] {
                assert_eq!(g.reverses_orientation(), reflected);
                let mut point_words = [[[0; 4]; 4]; 2];
                let mut line_words = [[0; 4]; 6];
                let mut circle_words = [[0; 4]; 6];
                let image = g
                    .point_image(point, point_output(&mut point_words), &mut ps, TOKEN)
                    .unwrap();
                let line_image = g
                    .line_image(line, carrier_output(&mut line_words), &mut ls, TOKEN)
                    .unwrap();
                let circle_image = g
                    .circle_image(circle, carrier_output(&mut circle_words), &mut cs, TOKEN)
                    .unwrap();
                let (x, y) = (view(image.x()), view(image.y()));
                let transformed = PointInput { x: &x, y: &y };
                assert_point(transformed, expected);
                assert!(
                    predicates
                        .point_membership(
                            transformed,
                            CanonicalCarrier::Line(line_image.as_input())
                        )
                        .unwrap()
                );
                assert!(
                    predicates
                        .point_membership(
                            transformed,
                            CanonicalCarrier::Circle(circle_image.as_input())
                        )
                        .unwrap()
                );
                assert_eq!(
                    circle_image
                        .as_input()
                        .radius_squared
                        .numerator()
                        .magnitude()
                        .limbs(),
                    &[20]
                );
                assert!(same_rational(line_image.as_input().a, &one, TOKEN).unwrap());
                let image = g
                    .point_image(cancels, point_output(&mut point_words), &mut ps, TOKEN)
                    .unwrap();
                assert!(if reflected {
                    image.y().as_rational().is_some()
                } else {
                    image.x().as_rational().is_some()
                });
            }
        },
    );
}

#[test]
fn similarity_line_image_normalizes_second_pivot_after_signed_rescaling() {
    use IntegerSign::{Negative, Positive, Zero};
    let [zero, one, two, minus_one, minus_two, minus_three, six] = [
        (Zero, &[][..]),
        (Positive, &[1]),
        (Positive, &[2]),
        (Negative, &[1]),
        (Negative, &[2]),
        (Negative, &[3]),
        (Positive, &[6]),
    ]
    .map(|(sign, n)| field_integer(sign, n, TOKEN).unwrap());
    let g = RationalSimilarity::from_matrix(
        [[&one, &minus_one], [&one, &one]],
        [&two, &minus_one],
        TOKEN,
    )
    .unwrap();
    let x = QuadraticRef::rational(&one);
    let y = QuadraticRef::rational(&two);
    let source = PointInput { x: &x, y: &y };
    let mut point_words = [[[0; 2]; 4]; 2];
    let mut point_scratch = scratch::<6>(2);
    let mut point_storage = FieldStorage::from_buffer(&mut point_scratch, [2; 6], 2).unwrap();
    let image = g
        .point_image(
            source,
            point_output(&mut point_words),
            &mut point_storage,
            TOKEN,
        )
        .unwrap();
    let [x, y] = [view(image.x()), view(image.y())];
    let transformed = PointInput { x: &x, y: &y };
    assert_point(transformed, [r(1, 1), r(2, 1)]);

    let mut line_words = [[0; 2]; 6];
    let mut line_scratch = scratch::<7>(2);
    let mut line_storage = FieldStorage::from_buffer(&mut line_scratch, [2; 7], 2).unwrap();
    let cap = quadratic_comparison_capacity(8).unwrap();
    let mut work = vec![0; cap.amplitude_layout().capacity()];
    let mut predicates = SupportPredicates::new(&mut work, &cap, TOKEN).unwrap();
    // 两个方程表示同一条线。变换后法向首分量为零，第二分量异号。
    for (normal, constant) in [(&one, &minus_three), (&minus_two, &six)] {
        let image = g
            .line_image(
                RationalLineInput {
                    a: normal,
                    b: normal,
                    c: constant,
                },
                carrier_output(&mut line_words),
                &mut line_storage,
                TOKEN,
            )
            .unwrap();
        let line = image.as_input();
        for (actual, expected) in [(line.a, &zero), (line.b, &one), (line.c, &minus_two)] {
            assert!(same_rational(actual, expected, TOKEN).unwrap());
        }
        assert!(
            predicates
                .point_membership(transformed, CanonicalCarrier::Line(line))
                .unwrap()
        );
    }
}

fn view<'a, 'o>(value: &'a ExactCoordinate<'o>) -> QuadraticRef<'a, 'o, 'o> {
    value
        .quadratic_view(&mut [0; 4], &mut [0; 4], &mut [0; 4], TOKEN)
        .unwrap()
}

fn point_output<const N: usize>([x, y]: &mut [[[u32; N]; 4]; 2]) -> [[RationalSlot<'_>; 2]; 2] {
    fn coordinate<const N: usize>([u, d, r, s]: &mut [[u32; N]; 4]) -> [RationalSlot<'_>; 2] {
        [
            RationalSlot {
                numerator: u,
                denominator: d,
            },
            RationalSlot {
                numerator: r,
                denominator: s,
            },
        ]
    }
    [coordinate(x), coordinate(y)]
}

fn carrier_output<const N: usize>(
    [an, ad, bn, bd, cn, cd]: &mut [[u32; N]; 6],
) -> [RationalSlot<'_>; 3] {
    [
        RationalSlot {
            numerator: an,
            denominator: ad,
        },
        RationalSlot {
            numerator: bn,
            denominator: bd,
        },
        RationalSlot {
            numerator: cn,
            denominator: cd,
        },
    ]
}
