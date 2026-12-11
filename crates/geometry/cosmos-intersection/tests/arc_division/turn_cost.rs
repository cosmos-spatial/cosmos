use super::{
    TOKEN,
    domain::check_point,
    overlap_support::{
        segment::{q, r},
        with_points,
    },
    slots, with_circle,
};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::{
    ArcDirection::{Clockwise, Counterclockwise},
    ArcDomainPlan, ArcDomainWorkspace, ArcRatioDomain, arc_domain_layout,
    arc_domain_layout_for_source, arc_domain_probe_words, decide_arc_ratio_domain,
};
use cosmos_numeric::{
    IntegerSign, NaturalCapacity, RationalRef, integer_from_parts, natural_from_canonical_limbs,
    quadratic_comparison_capacity,
};

#[test]
fn rational_turns_follow_actual_direction_and_accept_exact_thirty_degree_table() {
    let z = r(0, 1);
    with_points([r(1, 1), z, z, r(-1, 1), z, z, z, z], |[s, t, ..]| {
        with_circle([s, t], Counterclockwise, [0, 0, 1], |source| {
            let x = q((0, 1), true, (3, 4));
            check_point(source, [1, 9], None, Some([x, r(1, 2)]));
            check_point(source.reversed(), [8, 9], None, Some([x, r(1, 2)]));
        });
        with_circle([s, t], Clockwise, [0, 0, 1], |source| {
            check_point(source, [1, 9], None, None)
        });
    });
    with_points(
        [r(2, 1), r(1, 1), r(-2, 1), r(-1, 1), z, z, z, z],
        |[s, t, ..]| {
            with_circle([s, t], Counterclockwise, [0, 0, 5], |source| {
                check_point(
                    source,
                    [1, 4],
                    None,
                    Some([q((0, 1), true, (1, 2)), q((0, 1), true, (9, 2))]),
                );
            });
        },
    );
}

#[test]
fn pure_rational_non_turn_keeps_complete_source_projection() {
    let z = r(0, 1);
    with_points(
        [r(1, 1), z, r(-117, 125), r(44, 125), z, z, z, z],
        |[s, t, ..]| {
            with_circle([s, t], Counterclockwise, [0, 0, 1], |source| {
                check_point(source, [1, 3], None, Some([r(3, 5), r(4, 5)]))
            });
        },
    );
}

#[test]
fn endpoint_fields_do_not_determine_the_result_field() {
    let z = r(0, 1);
    let d = q((0, 1), true, (1, 2));
    let n = q((0, 1), false, (1, 2));
    with_points([d, d, n, d, z, z, z, z], |[s, t, ..]| {
        with_circle([s, t], Counterclockwise, [0, 0, 1], |source| {
            check_point(source, [1, 3], None, None)
        });
    });
    let d3 = q((0, 1), true, (3, 4));
    with_points([d3, r(1, 2), r(-1, 2), d3, z, z, z, z], |[s, t, ..]| {
        with_circle([s, t], Counterclockwise, [0, 0, 1], |source| {
            check_point(source, [1, 6], None, Some([d, d]))
        });
    });
    with_points([d, d, r(-1, 2), d3, z, z, z, z], |[s, t, ..]| {
        with_circle([s, t], Counterclockwise, [0, 0, 1], |source| {
            check_point(source, [1, 5], None, Some([r(1, 2), d3]));
        });
    });
    // 用 2+i 旋转并缩放上一组端点，使两个点的首根内数分别为 3 与 3/4。
    with_points(
        [
            q((-1, 2), true, (3, 1)),
            q((1, 1), true, (3, 4)),
            q((-1, 1), false, (3, 4)),
            q((-1, 2), true, (3, 1)),
            z,
            z,
            z,
            z,
        ],
        |[s, t, ..]| {
            with_circle([s, t], Counterclockwise, [0, 0, 5], |source| {
                check_point(source, [1, 6], None, Some([d, q((0, 1), true, (9, 2))]));
            });
        },
    );
}

#[test]
fn oversized_denominator_proves_outside_only_after_checked_rational_turn() {
    let cap = NaturalCapacity::for_max_bits(98).unwrap();
    let numerator = integer_from_parts(
        IntegerSign::Positive,
        natural_from_canonical_limbs(&[1], TOKEN).unwrap(),
        TOKEN,
    )
    .unwrap();
    let denominator = natural_from_canonical_limbs(&[1, 0, 0, 1], TOKEN).unwrap();
    let mut raw = [[0; 4]; 4];
    let ratio = RationalRef::check_reduced_parts(
        numerator,
        denominator,
        raw.each_mut().map(|s| &mut s[..]),
        &cap,
        &cap,
        TOKEN,
    )
    .unwrap();
    let cap = quadratic_comparison_capacity(8).unwrap();
    let plan = ArcDomainPlan {
        field_width: 2,
        coefficient_width: 0,
        polynomial_width: 0,
        polynomial_work_width: 0,
        prime_limit: 0,
        comparison: &cap,
    };
    assert_eq!(
        arc_domain_layout(&ratio, &plan, TOKEN).err().unwrap().code,
        ErrorCode::RepresentationCapacityExceeded
    );
    let z = r(0, 1);
    with_points(
        [r(1, 1), z, z, r(1, 1), r(3, 5), r(4, 5), z, z],
        |[s, t, other, _]| {
            let words = arc_domain_probe_words(&plan).unwrap();
            let mut probe = vec![0; words];
            with_circle([s, t], Counterclockwise, [0, 0, 1], |source| {
                let layout =
                    arc_domain_layout_for_source(source, &ratio, &plan, &mut probe, TOKEN).unwrap();
                assert_eq!(layout.fields, words);
                assert_eq!(
                    [
                        layout.comparison,
                        layout.coefficients,
                        layout.low_degree,
                        layout.order
                    ],
                    [0; 4]
                );
                assert_eq!(layout.turns, [0; 2]);
                let mut fields = vec![0; layout.fields];
                let mut out = [[[[91; 2]; 2]; 2]; 2];
                let mut do_it = |fields: &mut [u32], token| {
                    decide_arc_ratio_domain(
                        source,
                        &ratio,
                        None,
                        slots(&mut out),
                        ArcDomainWorkspace {
                            fields,
                            comparison: &mut [],
                            coefficients: &mut [],
                            low_degree: &mut [],
                            order: &mut [],
                            turns: [&mut [], &mut []],
                        },
                        &plan,
                        token,
                    )
                    .map(|r| matches!(r, ArcRatioDomain::OutsideDomain))
                };
                assert!(do_it(&mut fields, TOKEN).unwrap());
                assert_eq!(
                    do_it(&mut [], TOKEN).unwrap_err().code,
                    ErrorCode::RepresentationCapacityExceeded
                );
                let state = CancellationState::new();
                state.request_cancel();
                assert_eq!(
                    do_it(&mut fields, state.token()).unwrap_err().code,
                    ErrorCode::Cancelled
                );
                assert_eq!(out, [[[[91; 2]; 2]; 2]; 2]);
            });
            with_circle([s, other], Counterclockwise, [0, 0, 1], |source| {
                assert_eq!(
                    arc_domain_layout_for_source(source, &ratio, &plan, &mut probe, TOKEN)
                        .err()
                        .unwrap()
                        .code,
                    ErrorCode::RepresentationCapacityExceeded
                )
            });
        },
    );
}
