use super::{
    TOKEN, create, int,
    overlap_support::{
        segment::{q, r},
        with_points,
    },
    slots, work,
};
use cosmos_intersection::{
    CanonicalCarrier, CenterPointCircle, RationalLineInput, SupportPredicates, TwoPointLine,
    circle_from_center_point, line_through_two_points, verify_center_point_circle_denial,
    verify_two_point_line_denial,
};
use cosmos_numeric::{
    FieldStorage,
    IntegerSign::{Negative, Positive, Zero},
    quadratic_comparison_capacity, same_rational,
};

#[test]
fn conjugate_line_builds_or_proves_noninclusion_in_either_input_order() {
    with_points(
        [
            q((1, 1), true, (2, 1)),
            q((2, 1), true, (8, 1)),
            r(0, 1),
            r(0, 1),
            r(1, 1),
            r(0, 1),
            r(1, 1),
            r(2, 1),
        ],
        |[radical, origin, off, on]| {
            let mut words = work([3; 8], 3);
            let mut store = FieldStorage::from_buffer(&mut words, [3; 8], 3).unwrap();
            let mut check_words = work([3; 6], 3);
            let mut check = FieldStorage::from_buffer(&mut check_words, [3; 6], 3).unwrap();
            let mut values = [[[0; 3]; 2]; 3];
            let fraction = create(-1, 2);
            let [o, one, minus_half] = [
                int(Zero, &[]),
                int(Positive, &[1]),
                fraction.as_ref(TOKEN).unwrap(),
            ];
            for points in [[radical, origin], [origin, radical], [origin, on]] {
                let TwoPointLine::InDomain(line) =
                    line_through_two_points(points, slots(&mut values), &mut store, TOKEN).unwrap()
                else {
                    panic!("已知点组须落在 y=2x");
                };
                let line = line.as_input();
                for (a, b) in [(line.a, &one), (line.b, &minus_half), (line.c, &o)] {
                    assert!(same_rational(a, b, TOKEN).unwrap());
                }
            }
            for points in [[off, radical], [radical, off]] {
                let TwoPointLine::OutsideDomain { conjugate_line } =
                    line_through_two_points(points, slots(&mut values), &mut store, TOKEN).unwrap()
                else {
                    panic!("共轭线外的点不能构成有理直线");
                };
                assert!(
                    verify_two_point_line_denial(
                        points,
                        conjugate_line.as_input(),
                        &mut check,
                        TOKEN
                    )
                    .unwrap()
                );
                assert!(
                    !verify_two_point_line_denial(
                        points,
                        RationalLineInput {
                            a: &o,
                            b: &one,
                            c: &o
                        },
                        &mut check,
                        TOKEN
                    )
                    .unwrap()
                );
            }
            assert!(matches!(
                line_through_two_points([radical, radical], slots(&mut values), &mut store, TOKEN)
                    .unwrap(),
                TwoPointLine::RepeatedPoint
            ));
        },
    );
}

#[test]
fn centered_circle_verifies_the_nonzero_radical_witness() {
    let [z, one, two, neg_two] = [
        int(Zero, &[]),
        int(Positive, &[1]),
        int(Positive, &[2]),
        int(Negative, &[2]),
    ];
    with_points(
        [
            q((0, 1), true, (2, 1)),
            r(1, 1),
            r(0, 1),
            r(1, 1),
            r(0, 1),
            r(0, 1),
            r(0, 1),
            r(0, 1),
        ],
        |[p, center, ..]| {
            let mut words = work([3; 11], 3);
            let mut store = FieldStorage::from_buffer(&mut words, [3; 11], 3).unwrap();
            let mut check_words = work([3; 9], 3);
            let mut check = FieldStorage::from_buffer(&mut check_words, [3; 9], 3).unwrap();
            let mut values = [[[0; 3]; 2]; 3];
            let CenterPointCircle::InDomain(c) =
                circle_from_center_point([&z, &one], p, slots(&mut values), &mut store, TOKEN)
                    .unwrap()
            else {
                panic!("圆心在共轭对的垂直平分线上");
            };
            assert!(same_rational(c.as_input().radius_squared, &two, TOKEN).unwrap());
            let cap = quadratic_comparison_capacity(12).unwrap();
            let mut workspace = vec![0; cap.amplitude_layout().capacity()];
            let mut predicates = SupportPredicates::new(&mut workspace, &cap, TOKEN).unwrap();
            assert!(
                predicates
                    .point_membership(p, CanonicalCarrier::Circle(c.as_input()))
                    .unwrap()
            );
            assert!(matches!(
                circle_from_center_point([&z, &one], center, slots(&mut values), &mut store, TOKEN)
                    .unwrap(),
                CenterPointCircle::ZeroRadius
            ));
            let CenterPointCircle::OutsideDomain {
                radical_coefficient,
            } = circle_from_center_point([&one, &one], p, slots(&mut values), &mut store, TOKEN)
                .unwrap()
            else {
                panic!("平方距离有非零根项");
            };
            assert!(same_rational(&radical_coefficient, &neg_two, TOKEN).unwrap());
            assert!(
                verify_center_point_circle_denial(
                    [&one, &one],
                    p,
                    &radical_coefficient,
                    &mut check,
                    TOKEN
                )
                .unwrap()
            );
            assert!(
                !verify_center_point_circle_denial([&one, &one], p, &two, &mut check, TOKEN)
                    .unwrap()
            );
        },
    );
}
