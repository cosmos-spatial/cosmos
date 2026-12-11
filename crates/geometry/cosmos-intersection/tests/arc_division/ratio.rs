use super::{
    TOKEN,
    overlap_support::{
        segment::{q, r},
        with_points,
    },
    with_circle, work,
};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::{
    ArcDirection::{Clockwise, Counterclockwise},
    PointInput, QualifiedFragment, verify_arc_ratio_point,
};
use cosmos_numeric::{
    FieldStorage, IntegerSign, NaturalCapacity, RationalRef, create_rational_from_i128,
    integer_from_parts, natural_from_canonical_limbs, quadratic_comparison_capacity,
};

fn rational_widths() -> [usize; 144] {
    let mut widths = [0; 144];
    widths[4] = 1;
    for i in (5..=117).step_by(8) {
        widths[i] = 1;
    }
    widths[125..128].fill(1);
    widths
}

fn check(
    source: QualifiedFragment<'_, '_, '_>,
    candidate: PointInput<'_, '_, '_>,
    [a, b]: [i128; 2],
) -> bool {
    let value = create_rational_from_i128(a, b).unwrap();
    let value = value.as_ref(TOKEN).unwrap();
    let mut words = work([8; 144], 8);
    let mut algebra = FieldStorage::from_buffer(&mut words, [8; 144], 8).unwrap();
    let cap = quadratic_comparison_capacity(18).unwrap();
    let mut comparison = vec![0; cap.amplitude_layout().capacity()];
    verify_arc_ratio_point(
        source,
        candidate,
        &value,
        &mut algebra,
        [&mut [0; 4], &mut [0; 4]],
        (&mut comparison, &cap),
        TOKEN,
    )
    .unwrap()
}

#[test]
fn equal_cubes_on_a_270_degree_arc_are_distinguished_by_turns() {
    let z = r(0, 1);
    let one = r(1, 1);
    let minus = r(-1, 1);
    with_points(
        [one, z, z, minus, z, one, q((0, 1), false, (3, 4)), r(-1, 2)],
        |[s, t, right, wrong]| {
            with_circle([s, t], Counterclockwise, [0, 0, 1], |source| {
                assert!(check(source, right, [1, 3]));
                assert!(!check(source, wrong, [1, 3]));
                assert!(check(source.reversed(), right, [2, 3]));
                assert!(!check(source.reversed(), wrong, [2, 3]));
                assert!(check(source, s, [0, 1]));
                assert!(check(source, t, [1, 1]));
                assert!(!check(source, s, [1, 1]));
            });
        },
    );
}

fn repeated_winding(unit: u8, n: i128) -> (u8, usize) {
    let mut phase = 0;
    let mut turns = 0;
    for _ in 0..n {
        let product = (phase + unit) % 4;
        if product < phase {
            turns += 1;
        }
        phase = product;
    }
    (phase, turns)
}

#[test]
fn binary_phase_lift_matches_repeated_quarter_turns_in_both_directions() {
    let z = r(0, 1);
    let one = r(1, 1);
    let minus = r(-1, 1);
    with_points([one, z, z, one, minus, z, z, minus], |points| {
        for (order, direction) in [([1, 2, 3, 0], Counterclockwise), ([2, 1, 0, 3], Clockwise)] {
            let [s, m1, m2, t] = order.map(|i| points[i]);
            with_circle([s, t], direction, [0, 0, 1], |source| {
                let widths = rational_widths();
                let mut words = work(widths, 1);
                let mut algebra = FieldStorage::from_buffer(&mut words, widths, 1).unwrap();
                let cap = quadratic_comparison_capacity(4).unwrap();
                let mut comparison = vec![0; cap.amplitude_layout().capacity()];
                for b in 2..=8 {
                    for a in 1..b {
                        let ratio = create_rational_from_i128(a, b).unwrap();
                        let ratio = ratio.as_ref(TOKEN).unwrap();
                        for (unit, candidate) in [(1, m1), (2, m2)] {
                            let expected = repeated_winding(unit, b) == repeated_winding(3, a);
                            let result = verify_arc_ratio_point(
                                source,
                                candidate,
                                &ratio,
                                &mut algebra,
                                [&mut [0; 1], &mut [0; 1]],
                                (&mut comparison, &cap),
                                TOKEN,
                            )
                            .unwrap();
                            assert_eq!(result, expected, "{unit}, {a}/{b}");
                        }
                    }
                }
            });
        }
    });
}

#[test]
fn related_root_tables_and_nonunit_radius_preserve_exact_value() {
    let p = q((2, 1), true, (2, 1));
    let ny = q((-1, 1), false, (2, 1));
    let y = q((-1, 1), true, (2, 1));
    let nx = q((2, 1), false, (2, 1));
    let z = r(0, 1);
    with_points([p, y, p, ny, nx, y, z, z], |[s, t, candidate, _]| {
        with_circle([s, t], Counterclockwise, [2, -1, 4], |source| {
            assert!(check(source, candidate, [1, 3]));
            assert!(check(source.reversed(), candidate, [2, 3]));
        });
    });
}

#[test]
fn arbitrary_word_exponents_need_checked_counts_and_preserve_input_failures() {
    // b=2^256+3。i^b 与 −i 同相位，圈数不同，不能只按指数低位比较。
    let mut d = [0; 9];
    d[0] = 3;
    d[8] = 1;
    let numerator = integer_from_parts(
        IntegerSign::Positive,
        natural_from_canonical_limbs(&[1], TOKEN).unwrap(),
        TOKEN,
    )
    .unwrap();
    let denominator = natural_from_canonical_limbs(&d, TOKEN).unwrap();
    let cap = NaturalCapacity::for_max_bits(257).unwrap();
    let scratch = NaturalCapacity::for_max_bits(258).unwrap();
    let mut words = [[0; 9]; 4];
    let ratio = RationalRef::check_reduced_parts(
        numerator,
        denominator,
        words.each_mut().map(|w| &mut w[..]),
        &cap,
        &scratch,
        TOKEN,
    )
    .unwrap();
    let z = r(0, 1);
    with_points(
        [
            r(1, 1),
            z,
            z,
            r(-1, 1),
            z,
            r(1, 1),
            q((0, 1), true, (2, 1)),
            q((0, 1), true, (3, 1)),
        ],
        |[s, t, m, invalid]| {
            with_circle([s, t], Counterclockwise, [0, 0, 1], |source| {
                let widths = rational_widths();
                let mut words = work(widths, 1);
                let mut algebra = FieldStorage::from_buffer(&mut words, widths, 1).unwrap();
                let cap = quadratic_comparison_capacity(4).unwrap();
                let mut compare = vec![0; cap.amplitude_layout().capacity()];
                assert!(
                    !verify_arc_ratio_point(
                        source,
                        m,
                        &ratio,
                        &mut algebra,
                        [&mut [0; 9], &mut []],
                        (&mut compare, &cap),
                        TOKEN
                    )
                    .unwrap()
                );
                assert_eq!(
                    verify_arc_ratio_point(
                        source,
                        m,
                        &ratio,
                        &mut algebra,
                        [&mut [0; 1], &mut []],
                        (&mut compare, &cap),
                        TOKEN
                    )
                    .unwrap_err()
                    .code,
                    ErrorCode::RepresentationCapacityExceeded
                );
                assert_eq!(
                    verify_arc_ratio_point(
                        source,
                        invalid,
                        &ratio,
                        &mut algebra,
                        [&mut [], &mut []],
                        (&mut compare, &cap),
                        TOKEN
                    )
                    .unwrap_err()
                    .code,
                    ErrorCode::ContractMismatch
                );
                let state = CancellationState::new();
                state.request_cancel();
                assert_eq!(
                    verify_arc_ratio_point(
                        source,
                        m,
                        &ratio,
                        &mut algebra,
                        [&mut [], &mut []],
                        (&mut [], &cap),
                        state.token()
                    )
                    .unwrap_err()
                    .code,
                    ErrorCode::Cancelled
                );
                assert_eq!(
                    verify_arc_ratio_point(
                        source,
                        m,
                        &ratio,
                        &mut algebra,
                        [&mut [], &mut []],
                        (&mut [], &cap),
                        TOKEN
                    )
                    .unwrap_err()
                    .code,
                    ErrorCode::RepresentationCapacityExceeded
                );
            })
        },
    );
}

#[test]
fn nonperiodic_rational_phase_requires_actual_multilimb_coefficients() {
    let z = r(0, 1);
    let one = r(1, 1);
    with_points([one, z, z, one, r(3, 5), r(4, 5), z, z], |[s, t, m, _]| {
        with_circle([s, t], Counterclockwise, [0, 0, 1], |source| {
            let ratio = create_rational_from_i128(1, 29).unwrap();
            let ratio = ratio.as_ref(TOKEN).unwrap();
            let cap = quadratic_comparison_capacity(12).unwrap();
            let mut comparison = vec![0; cap.amplitude_layout().capacity()];
            let widths = rational_widths();
            for size in [1, 12] {
                let widths = widths.map(|n| n * size);
                let mut words = work(widths, size);
                let mut storage = FieldStorage::from_buffer(&mut words, widths, size).unwrap();
                let result = verify_arc_ratio_point(
                    source,
                    m,
                    &ratio,
                    &mut storage,
                    [&mut [0; 1], &mut []],
                    (&mut comparison, &cap),
                    TOKEN,
                );
                if size == 1 {
                    assert_eq!(
                        result.unwrap_err().code,
                        ErrorCode::RepresentationCapacityExceeded
                    );
                } else {
                    assert!(!result.unwrap());
                }
            }
        });
    });
}
