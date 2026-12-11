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
    ArcDirection::Counterclockwise, ArcDomainPlan, ArcDomainWorkspace, ArcRatioDomain, PointInput,
    QualifiedFragment, arc_axis_coefficient_count, arc_domain_layout, arc_domain_layout_for_source,
    arc_domain_probe_words, decide_arc_ratio_domain, derive_arc_axis_cover, verify_arc_axis_cover,
};
use cosmos_numeric::{
    FieldStorage, IntegerSign, RationalRef, create_rational_from_i128, field_integer,
    quadratic_comparison_capacity, same_rational,
};
use cosmos_polynomial::Polynomial;

pub(super) fn check_point(
    source: QualifiedFragment<'_, '_, '_>,
    [a, b]: [i128; 2],
    guess: Option<PointInput<'_, '_, '_>>,
    expected: Option<[Scalar; 2]>,
) {
    let cap = quadratic_comparison_capacity(128).unwrap();
    let plan = ArcDomainPlan {
        field_width: 16,
        coefficient_width: 16,
        polynomial_width: 64,
        polynomial_work_width: 128,
        prime_limit: 31,
        comparison: &cap,
    };
    let ratio = create_rational_from_i128(a, b).unwrap();
    let ratio = ratio.as_ref(TOKEN).unwrap();
    let layout = if guess.is_some() {
        arc_domain_layout(&ratio, &plan, TOKEN).unwrap()
    } else {
        let mut probe = vec![0; arc_domain_probe_words(&plan).unwrap()];
        arc_domain_layout_for_source(source, &ratio, &plan, &mut probe, TOKEN).unwrap()
    };
    let mut fields = vec![0; layout.fields];
    let mut compare = vec![0; layout.comparison];
    let mut coefficients = vec![0; layout.coefficients];
    let mut low_degree = vec![0; layout.low_degree];
    let mut order = vec![0; layout.order];
    let [mut lhs, mut rhs] = layout.turns.map(|count| vec![0; count]);
    let mut out = [[[[87; 8]; 2]; 2]; 2];
    let result = decide_arc_ratio_domain(
        source,
        &ratio,
        guess,
        slots(&mut out),
        ArcDomainWorkspace {
            fields: &mut fields,
            comparison: &mut compare,
            coefficients: &mut coefficients,
            low_degree: &mut low_degree,
            order: &mut order,
            turns: [&mut lhs, &mut rhs],
        },
        &plan,
        TOKEN,
    )
    .unwrap();
    match (result, expected) {
        (ArcRatioDomain::InDomain(point), Some(expected)) => {
            let [x, y] = view(&point);
            assert_point(PointInput { x: &x, y: &y }, expected);
        }
        (ArcRatioDomain::OutsideDomain, None) => assert_eq!(out, [[[[87; 8]; 2]; 2]; 2]),
        _ => panic!("源绑定的单点域判定与已知结果不符"),
    }
}

#[test]
fn quarter_arc_one_half_one_third_and_one_fifth_reach_exact_classification() {
    let z = r(0, 1);
    let one = r(1, 1);
    with_points([one, z, z, one, z, z, z, z], |[p, t, ..]| {
        with_circle([p, t], Counterclockwise, [0, 0, 1], |source| {
            let half = q((0, 1), true, (1, 2));
            let thirty = q((0, 1), true, (3, 4));
            check_point(source, [0, 1], None, Some([one, z]));
            check_point(source, [1, 1], None, Some([z, one]));
            check_point(source, [1, 2], None, Some([half, half]));
            check_point(source, [1, 3], None, Some([thirty, r(1, 2)]));
            check_point(source, [1, 5], None, None);
        })
    });
}

#[test]
fn sixth_of_slanted_semicircle_uses_negative_y_rotation_and_shared_domain() {
    let z = r(0, 1);
    with_points(
        [
            q((-1, 2), true, (3, 1)),
            q((1, 1), true, (3, 4)),
            q((1, 2), false, (3, 1)),
            q((-1, 1), false, (3, 4)),
            z,
            z,
            z,
            z,
        ],
        |[s, t, ..]| {
            with_circle([s, t], Counterclockwise, [0, 0, 5], |source| {
                // 有理向量 (2,1) 先转 30° 得到 S，再转 30° 得到预期结果。
                // 两枚坐标的中心均非零，根内数 3/4 与 3 属于同一二次域。
                check_point(
                    source,
                    [1, 6],
                    None,
                    Some([q((1, 1), false, (3, 4)), q((1, 2), true, (3, 1))]),
                );
            });
        },
    );
}

#[test]
fn checked_empty_x_axis_skips_y_and_pairing_storage() {
    let z = r(0, 1);
    with_points([r(1, 1), z, r(3, 5), r(4, 5), z, z, z, z], |[s, t, ..]| {
        with_circle([s, t], Counterclockwise, [0, 0, 1], |source| {
            // X 的内部覆盖是 8X³−6X−6/5。乘 5/2 后由素数 3 的
            // Eisenstein 判据不可约，故 X 的有理和实二次候选集为空。
            let ratio = create_rational_from_i128(1, 3).unwrap();
            let ratio = ratio.as_ref(TOKEN).unwrap();
            let cap = quadratic_comparison_capacity(16).unwrap();
            let mut plan = ArcDomainPlan {
                field_width: 8,
                coefficient_width: 8,
                polynomial_width: 16,
                polynomial_work_width: 32,
                prime_limit: 31,
                comparison: &cap,
            };
            let n = arc_axis_coefficient_count(&ratio, TOKEN).unwrap();
            let mut fields = work([8; 141], 8);
            let mut coefficients = vec![0; Polynomial::words(n, plan.coefficient_width).unwrap()];
            let one = cosmos_polynomial::low_degree_words(n, plan.polynomial_width).unwrap();
            let mut low = vec![
                0;
                2 * one
                    + cosmos_polynomial::Workspace::words(plan.polynomial_work_width)
                        .unwrap()
            ];
            let mut out = [[[[87; 2]; 2]; 2]; 2];
            let mut run = |plan: &ArcDomainPlan<'_>| {
                let result = decide_arc_ratio_domain(
                    source,
                    &ratio,
                    None,
                    slots(&mut out),
                    ArcDomainWorkspace {
                        fields: &mut fields,
                        comparison: &mut [],
                        coefficients: &mut coefficients,
                        low_degree: &mut low,
                        order: &mut [],
                        turns: [&mut [], &mut []],
                    },
                    plan,
                    TOKEN,
                )?;
                Ok::<_, cosmos_foundation::Error>(matches!(result, ArcRatioDomain::OutsideDomain))
            };
            assert!(run(&plan).unwrap());
            plan.prime_limit = 0;
            assert_eq!(run(&plan).unwrap_err().code, ErrorCode::BudgetExceeded);
            assert_eq!(out, [[[[87; 2]; 2]; 2]; 2]);
        });
    });
}

#[test]
fn translated_nonunit_radius_and_long_arc_wrong_guess_use_actual_source() {
    let z = r(0, 1);
    with_points([r(7, 1), r(-2, 1), r(5, 1), z, z, z, z, z], |[s, t, ..]| {
        with_circle([s, t], Counterclockwise, [5, -2, 4], |source| {
            check_point(
                source,
                [1, 3],
                None,
                Some([q((5, 1), true, (3, 1)), r(-1, 1)]),
            );
        });
    });
    with_points(
        [
            r(1, 1),
            z,
            z,
            r(-1, 1),
            q((0, 1), false, (3, 4)),
            r(-1, 2),
            z,
            z,
        ],
        |[s, t, wrong, _]| {
            with_circle([s, t], Counterclockwise, [0, 0, 1], |source| {
                check_point(source, [1, 3], Some(wrong), Some([z, r(1, 1)]));
            });
        },
    );
}

fn sparse_coefficients(factors: &[i64; 4]) -> Vec<i64> {
    let mut coeff = vec![1];
    for &constant in factors {
        let mut next = vec![0; coeff.len() + 3];
        for (i, &value) in coeff.iter().enumerate() {
            next[i] += value * constant;
            next[i + 1] -= 6 * value;
            next[i + 3] += 8 * value;
        }
        coeff = next;
    }
    coeff
}

fn literal(value: i64, data: &mut [u32; 2]) -> RationalRef<'_, 'static> {
    let magnitude = value.unsigned_abs();
    *data = [magnitude as u32, (magnitude >> 32) as u32];
    let sign = if value == 0 {
        IntegerSign::Zero
    } else if value > 0 {
        IntegerSign::Positive
    } else {
        IntegerSign::Negative
    };
    let length = if value == 0 {
        0
    } else if data[1] == 0 {
        1
    } else {
        2
    };
    field_integer(sign, &data[..length], TOKEN).unwrap()
}

#[test]
fn source_cover_recomputes_two_formal_endpoint_signs_and_rejects_tampering() {
    let a = q((0, 1), true, (3, 4));
    let b = q((0, 1), false, (3, 4));
    let half = r(1, 2);
    let diagonal = q((0, 1), true, (1, 2));
    with_points(
        [a, half, b, half, diagonal, diagonal, r(0, 1), r(0, 1)],
        |[s, t, other, _]| {
            with_circle([s, t], Counterclockwise, [0, 0, 1], |source| {
                let ratio = create_rational_from_i128(1, 3).unwrap();
                let ratio = ratio.as_ref(TOKEN).unwrap();
                let n = arc_axis_coefficient_count(&ratio, TOKEN).unwrap();
                assert_eq!(n, 13);
                let count = Polynomial::words(n, 4).unwrap();
                let [mut x, mut y, mut cx, mut cy] = [(); 4].map(|_| vec![0; count]);
                let (mut x, mut y, mut cx, mut cy) = (
                    Polynomial::new(&mut x, n, 4, TOKEN).unwrap(),
                    Polynomial::new(&mut y, n, 4, TOKEN).unwrap(),
                    Polynomial::new(&mut cx, n, 4, TOKEN).unwrap(),
                    Polynomial::new(&mut cy, n, 4, TOKEN).unwrap(),
                );
                let mut words = work([8; 141], 8);
                let mut scratch = FieldStorage::from_buffer(&mut words, [8; 141], 8).unwrap();
                derive_arc_axis_cover(source, &ratio, [&mut x, &mut y], &mut scratch, TOKEN)
                    .unwrap();
                // 四个 X 像为 −√3、0、0、√3。直接展开 S₃²(S₃²−3)。
                let mut expected_x = sparse_coefficients(&[0; 4]);
                for (i, v) in [(2, 108), (4, -288), (6, 192)] {
                    expected_x[i] -= v;
                }
                // 四个 Y 像为 1、−2、−2、1。逐项乘四个小因子作为独立参考。
                let expected_y = sparse_coefficients(&[-1, 2, 2, -1]);
                for (axis, expected) in [(&x, expected_x), (&y, expected_y)] {
                    for (i, v) in expected.into_iter().enumerate() {
                        assert!(
                            same_rational(
                                &axis.coefficient(i, TOKEN).unwrap(),
                                &literal(v, &mut [0; 2]),
                                TOKEN
                            )
                            .unwrap()
                        );
                    }
                }
                assert!(
                    verify_arc_axis_cover(
                        source,
                        &ratio,
                        [&x, &y],
                        [&mut cx, &mut cy],
                        &mut scratch,
                        TOKEN
                    )
                    .unwrap()
                );
                with_circle([s, other], Counterclockwise, [0, 0, 1], |other| {
                    assert!(
                        !verify_arc_axis_cover(
                            other,
                            &ratio,
                            [&x, &y],
                            [&mut cx, &mut cy],
                            &mut scratch,
                            TOKEN
                        )
                        .unwrap()
                    );
                });
                y.set(0, &literal(7, &mut [0; 2]), TOKEN).unwrap();
                assert!(
                    !verify_arc_axis_cover(
                        source,
                        &ratio,
                        [&x, &y],
                        [&mut cx, &mut cy],
                        &mut scratch,
                        TOKEN
                    )
                    .unwrap()
                );
            })
        },
    );
}

#[test]
fn correct_guess_needs_no_polynomial_and_short_or_cancel_cannot_be_outside() {
    let z = r(0, 1);
    let one = r(1, 1);
    with_points(
        [one, z, r(-117, 125), r(44, 125), r(3, 5), r(4, 5), z, z],
        |[s, t, m, _]| {
            with_circle([s, t], Counterclockwise, [0, 0, 1], |source| {
                let ratio = create_rational_from_i128(1, 3).unwrap();
                let ratio = ratio.as_ref(TOKEN).unwrap();
                let cap = quadratic_comparison_capacity(12).unwrap();
                let plan = ArcDomainPlan {
                    field_width: 2,
                    coefficient_width: 0,
                    polynomial_width: 0,
                    polynomial_work_width: 0,
                    prime_limit: 0,
                    comparison: &cap,
                };
                let mut fields = work([2; 144], 2);
                let mut comparison = vec![0; cap.amplitude_layout().capacity()];
                let mut out = [[[[0; 2]; 2]; 2]; 2];
                let mut make = |guess, token| {
                    let result = decide_arc_ratio_domain(
                        source,
                        &ratio,
                        guess,
                        slots(&mut out),
                        ArcDomainWorkspace {
                            fields: &mut fields,
                            comparison: &mut comparison,
                            coefficients: &mut [],
                            low_degree: &mut [],
                            order: &mut [],
                            turns: [&mut [0; 1], &mut [0; 1]],
                        },
                        &plan,
                        token,
                    )?;
                    let ArcRatioDomain::InDomain(point) = result else {
                        panic!("容量失败不得判域外");
                    };
                    let [x, y] = view(&point);
                    assert_point(PointInput { x: &x, y: &y }, [r(3, 5), r(4, 5)]);
                    Ok::<_, cosmos_foundation::Error>(())
                };
                make(Some(m), TOKEN).unwrap();
                assert_eq!(
                    make(None, TOKEN).unwrap_err().code,
                    ErrorCode::RepresentationCapacityExceeded
                );
                let state = CancellationState::new();
                state.request_cancel();
                assert_eq!(
                    make(None, state.token()).unwrap_err().code,
                    ErrorCode::Cancelled
                );
            });
        },
    );
}
