use super::{
    TOKEN, create, int,
    overlap_support::{
        segment::{q, r},
        with_points,
    },
    slots, work,
};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::{
    CanonicalCarrier, SupportPredicates, ThreePointCircle, circle_through_three_points,
    verify_circle_contradiction,
};
use cosmos_numeric::{
    FieldStorage,
    IntegerSign::{Positive, Zero},
    quadratic_comparison_capacity, same_rational,
};

#[test]
fn circle_recovers_all_rows_and_rechecks_rank_denial_and_geometry() {
    let sqrt = |n, sign| q((0, 1), sign, (n, 1));
    let z = r(0, 1);
    let mut words = work([8; 70], 8);
    let mut store = FieldStorage::from_buffer(&mut words, [8; 70], 8).unwrap();
    let mut dir_words = work([8; 30], 8);
    let mut direction = FieldStorage::from_buffer(&mut dir_words, [8; 30], 8).unwrap();
    let mut check_words = work([8; 17], 8);
    let mut proof_check = FieldStorage::from_buffer(&mut check_words, [8; 17], 8).unwrap();
    let [zero, two] = [int(Zero, &[]), int(Positive, &[2])];
    with_points(
        [
            sqrt(2, true),
            z,
            sqrt(2, false),
            z,
            z,
            sqrt(3, true),
            z,
            sqrt(2, true),
        ],
        |[p, x, q, y]| {
            let mut out = [[[0; 8]; 2]; 3];
            let mut evidence = [[[0; 8]; 2]; 6];
            for points in [[p, x, q], [q, p, x], [x, q, p]] {
                let ThreePointCircle::OutsideDomain(witness) = circle_through_three_points(
                    points,
                    slots(&mut out),
                    slots(&mut evidence),
                    &mut store,
                    &mut direction,
                    TOKEN,
                )
                .unwrap() else {
                    panic!("三点非共线且有理系统不相容");
                };
                assert!(
                    verify_circle_contradiction(points, witness.weights(), &mut proof_check, TOKEN)
                        .unwrap()
                );
                assert!(
                    !verify_circle_contradiction(
                        [p, x, y],
                        witness.weights(),
                        &mut proof_check,
                        TOKEN
                    )
                    .unwrap()
                );
                assert!(
                    !verify_circle_contradiction(points, [&zero; 6], &mut proof_check, TOKEN)
                        .unwrap()
                );
            }
            let ThreePointCircle::InDomain(c) = circle_through_three_points(
                [p, x, y],
                slots(&mut out),
                slots(&mut evidence),
                &mut store,
                &mut direction,
                TOKEN,
            )
            .unwrap() else {
                panic!("三点都在 x²+y²=2 上");
            };
            let c = c.as_input();
            assert!(
                same_rational(c.h, &zero, TOKEN).unwrap()
                    && same_rational(c.k, &zero, TOKEN).unwrap()
            );
            assert!(same_rational(c.radius_squared, &two, TOKEN).unwrap());
            let cap = quadratic_comparison_capacity(12).unwrap();
            let mut words = vec![0; cap.amplitude_layout().capacity()];
            let mut predicate = SupportPredicates::new(&mut words, &cap, TOKEN).unwrap();
            for input in [p, x, y] {
                assert!(
                    predicate
                        .point_membership(input, CanonicalCarrier::Circle(c))
                        .unwrap()
                );
            }
            assert!(matches!(
                circle_through_three_points(
                    [p, x, p],
                    slots(&mut out),
                    slots(&mut evidence),
                    &mut store,
                    &mut direction,
                    TOKEN
                )
                .unwrap(),
                ThreePointCircle::RepeatedPoint
            ));
        },
    );
    for values in [
        [sqrt(2, true), z, sqrt(3, true), z, sqrt(5, true), z, z, z],
        [r(1, 1), z, r(2, 1), z, r(3, 1), z, z, z],
    ] {
        with_points(values, |[p, q, r, _]| {
            let (mut values, mut evidence) = ([[[93; 8]; 2]; 3], [[[93; 8]; 2]; 6]);
            let ThreePointCircle::Collinear(witness) = circle_through_three_points(
                [p, q, r],
                slots(&mut values),
                slots(&mut evidence),
                &mut store,
                &mut direction,
                TOKEN,
            )
            .unwrap() else {
                panic!("三不同点均位于 y=0");
            };
            assert!(
                verify_circle_contradiction([p, q, r], witness.weights(), &mut proof_check, TOKEN)
                    .unwrap()
            );
            assert_eq!(values, [[[93; 8]; 2]; 3]);
        });
    }
    // 相对于最后一点，两非有理点的横差同号、纵差严格异号，因此非共线。
    with_points(
        [
            q((1, 1), true, (2, 1)),
            q((2, 1), true, (8, 1)),
            q((2, 1), true, (3, 1)),
            q((1, 1), false, (3, 1)),
            r(1, 2),
            r(2, 3),
            z,
            z,
        ],
        |[p, q, r, _]| {
            let mut result = [[[0; 8]; 2]; 3];
            let mut evidence = [[[0; 8]; 2]; 6];
            let ThreePointCircle::OutsideDomain(witness) = circle_through_three_points(
                [p, q, r],
                slots(&mut result),
                slots(&mut evidence),
                &mut store,
                &mut direction,
                TOKEN,
            )
            .unwrap() else {
                panic!("双非零根式方程与有理点方程不相容");
            };
            assert!(
                verify_circle_contradiction([p, q, r], witness.weights(), &mut proof_check, TOKEN)
                    .unwrap()
            );
        },
    );
}

#[test]
fn rational_fast_path_does_not_touch_matrix_log_or_orientation_slots() {
    let z = r(0, 1);
    with_points(
        [r(1, 1), z, z, r(1, 1), r(-1, 1), z, z, z],
        |[p, q, r, _]| {
            let mut widths = [0; 70];
            widths[4..18].fill(1);
            let mut words = work(widths, 1);
            let mut fast = FieldStorage::from_buffer(&mut words, widths, 1).unwrap();
            let mut absent = FieldStorage::from_buffer(&mut [], [0; 30], 0).unwrap();
            let mut out = [[[0; 1]; 2]; 3];
            let mut evidence = [[[0; 0]; 2]; 6];
            let ThreePointCircle::InDomain(c) = circle_through_three_points(
                [p, q, r],
                slots(&mut out),
                slots(&mut evidence),
                &mut fast,
                &mut absent,
                TOKEN,
            )
            .unwrap() else {
                panic!("三个单位圆上的有理点");
            };
            let c = c.as_input();
            let [zero, one] = [int(Zero, &[]), int(Positive, &[1])];
            assert!(
                same_rational(c.h, &zero, TOKEN).unwrap()
                    && same_rational(c.k, &zero, TOKEN).unwrap()
            );
            assert!(same_rational(c.radius_squared, &one, TOKEN).unwrap());
            let cancel = CancellationState::new();
            cancel.request_cancel();
            let mut empty = FieldStorage::from_buffer(&mut [], [0; 70], 0).unwrap();
            for (token, code) in [
                (cancel.token(), ErrorCode::Cancelled),
                (TOKEN, ErrorCode::RepresentationCapacityExceeded),
            ] {
                assert_eq!(
                    circle_through_three_points(
                        [p, q, r],
                        slots(&mut out),
                        slots(&mut evidence),
                        &mut empty,
                        &mut absent,
                        token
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
fn rational_fast_path_recovers_translated_circle_with_nonzero_cross_terms() {
    let z = r(0, 1);
    with_points(
        [
            r(4, 1),
            r(6, 1),
            r(5, 1),
            r(-1, 1),
            r(-3, 1),
            r(-1, 1),
            z,
            z,
        ],
        |[p, q, r, _]| {
            let mut widths = [0; 70];
            widths[4..18].fill(1);
            let mut words = work(widths, 1);
            let mut storage = FieldStorage::from_buffer(&mut words, widths, 1).unwrap();
            let mut orientation = FieldStorage::from_buffer(&mut [], [0; 30], 0).unwrap();
            let mut out = [[[0; 1]; 2]; 3];
            let mut evidence = [[[0; 0]; 2]; 6];
            let ThreePointCircle::InDomain(circle) = circle_through_three_points(
                [p, q, r],
                slots(&mut out),
                slots(&mut evidence),
                &mut storage,
                &mut orientation,
                TOKEN,
            )
            .unwrap() else {
                panic!("有理三点应确定平移后的圆");
            };
            let input = circle.as_input();
            for (value, expected) in [
                (input.h, &[1][..]),
                (input.k, &[2]),
                (input.radius_squared, &[25]),
            ] {
                assert!(same_rational(value, &int(Positive, expected), TOKEN).unwrap());
            }
        },
    );
}

#[test]
fn circle_nonzero_centers_and_rebased_root_rows_keep_fractional_center() {
    let a = q((2, 3), true, (2, 1));
    let b = q((2, 3), false, (2, 1));
    let y = r(-3, 7);
    let c = q((2, 3), true, (18, 25));
    let d = q((-3, 7), true, (32, 25));
    let z = r(0, 1);
    with_points([a, y, b, y, c, d, z, z], |[a, b, c, _]| {
        let mut words = work([12; 70], 12);
        let mut storage = FieldStorage::from_buffer(&mut words, [12; 70], 12).unwrap();
        let mut absent = FieldStorage::from_buffer(&mut [], [0; 30], 0).unwrap();
        let mut out = [[[0; 8]; 2]; 3];
        let mut evidence = [[[0; 0]; 2]; 6];
        let ThreePointCircle::InDomain(circle) = circle_through_three_points(
            [a, b, c],
            slots(&mut out),
            slots(&mut evidence),
            &mut storage,
            &mut absent,
            TOKEN,
        )
        .unwrap() else {
            panic!("两个不同根基都满足同一有理圆");
        };
        let circle = circle.as_input();
        let h = create(2, 3);
        let k = create(-3, 7);
        let two = int(Positive, &[2]);
        for (actual, expected) in [
            (circle.h, &h.as_ref(TOKEN).unwrap()),
            (circle.k, &k.as_ref(TOKEN).unwrap()),
            (circle.radius_squared, &two),
        ] {
            assert!(same_rational(actual, expected, TOKEN).unwrap());
        }
    });
}
