use super::{cover::visit_source_axes, source_product::exponents};
use crate::{ArcDirection, PointInput, PrimitiveFragment, QualifiedFragment, RationalCircleInput};
use cosmos_foundation::CancellationToken;
use cosmos_numeric::{
    FieldStorage, IntegerSign, QuadraticBranch, QuadraticRef, RationalRef,
    create_rational_from_i128, field_integer, quadratic_comparison_capacity,
    rational_square_capacity, same_rational,
};
use cosmos_polynomial::Polynomial;

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn two_independent_roots_keep_both_internal_axes_at_full_degree() {
    let zero = field_integer(IntegerSign::Zero, &[], TOKEN).unwrap();
    let one = field_integer(IntegerSign::Positive, &[1], TOKEN).unwrap();
    let half = create_rational_from_i128(1, 2).unwrap();
    let three_quarters = create_rational_from_i128(3, 4).unwrap();
    let half = half.as_ref(TOKEN).unwrap();
    let three_quarters = three_quarters.as_ref(TOKEN).unwrap();
    let diagonal = positive_root(&zero, &half);
    let horizontal = positive_root(&zero, &three_quarters);
    let vertical = QuadraticRef::rational(&half);
    let start = PointInput {
        x: &diagonal,
        y: &diagonal,
    };
    let end = PointInput {
        x: &horizontal,
        y: &vertical,
    };
    let circle = RationalCircleInput {
        h: &zero,
        k: &zero,
        radius_squared: &one,
    };
    let cap = quadratic_comparison_capacity(8).unwrap();
    let mut compare = [0; 1024];
    let source = QualifiedFragment::validate(
        PrimitiveFragment::Arc {
            circle,
            endpoints: [start, end],
            direction: ArcDirection::Counterclockwise,
        },
        &mut compare,
        &cap,
        TOKEN,
    )
    .unwrap();
    let quarter = create_rational_from_i128(1, 4).unwrap();
    let exponent = exponents(&quarter.as_ref(TOKEN).unwrap(), TOKEN).unwrap();
    let mut coefficients = [0; 170];
    let mut axis = Polynomial::new(&mut coefficients, 17, 4, TOKEN).unwrap();
    let mut work = [0; 1160];
    let mut fields = FieldStorage::from_buffer(&mut work, [4; 141], 4).unwrap();

    // 两个独立换号给出 ±√6/2 ±√2/2。Y 与 X 的旋转相同，因为 (-i)^4=1。
    // 独立展开 (16X⁴−16X²+2)⁴−4(16X⁴−16X²+2)²+1，按升幂列全部系数。
    let expected: [i32; 17] = [
        1, 0, -256, 0, 5376, 0, -43008, 0, 168960, 0, -360448, 0, 425984, 0, -262144, 0, 65536,
    ];
    let mut checked_axes = 0;
    let ended_early = visit_source_axes(
        source,
        &exponent,
        &mut axis,
        None,
        &mut fields,
        true,
        TOKEN,
        |index, actual| {
            assert_eq!(index, checked_axes);
            assert_eq!(actual.len(TOKEN).unwrap(), expected.len());
            for (degree, value) in expected.into_iter().enumerate() {
                let magnitude = [value.unsigned_abs()];
                let (sign, words) = match value.cmp(&0) {
                    core::cmp::Ordering::Less => (IntegerSign::Negative, &magnitude[..]),
                    core::cmp::Ordering::Equal => (IntegerSign::Zero, &[][..]),
                    core::cmp::Ordering::Greater => (IntegerSign::Positive, &magnitude[..]),
                };
                let reference = field_integer(sign, words, TOKEN).unwrap();
                assert!(
                    same_rational(
                        &actual.coefficient(degree, TOKEN).unwrap(),
                        &reference,
                        TOKEN
                    )
                    .unwrap(),
                    "轴 {index} 的 {degree} 次系数不符"
                );
            }
            checked_axes += 1;
            Ok(false)
        },
    )
    .unwrap();
    assert!(!ended_early);
    assert_eq!(checked_axes, 2);
}

fn positive_root<'a, 'n, 'd>(
    center: &'a RationalRef<'n, 'd>,
    radicand: &'a RationalRef<'n, 'd>,
) -> QuadraticRef<'a, 'n, 'd> {
    let (s, r, c) = rational_square_capacity(radicand).unwrap();
    QuadraticRef::irrational(
        center,
        QuadraticBranch::Positive,
        radicand,
        &mut [0; 4],
        &mut [0; 4],
        &mut [0; 4],
        &s,
        &r,
        &c,
        TOKEN,
    )
    .unwrap()
}
