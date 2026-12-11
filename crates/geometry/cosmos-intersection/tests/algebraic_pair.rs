use cosmos_foundation::CancellationToken;
use cosmos_intersection::algebraic_pair::{
    AlgebraicCarrier::{Circle, Line}, AlgebraicCoordinateFormula, AlgebraicPair, AlgebraicPointFormula,
    algebraic_coordinate_cmp, algebraic_point_cmp, intersect_algebraic_carriers,
};
use cosmos_numeric::{IntegerSign, RadicalExpression, RadicalWorkspace, field_integer};
use core::cmp::Ordering::{Equal, Greater, Less};

const CANCEL: CancellationToken<'static> = CancellationToken::empty();

fn row(w: &mut RadicalWorkspace<'_, '_, '_>, terms: &[(usize, i64)]) -> usize {
    let digits: Vec<_> = terms.iter().map(|(_, value)| {
        let absolute = value.unsigned_abs();
        [absolute as u32, (absolute >> 32) as u32]
    }).collect();
    let values: Vec<_> = terms.iter().zip(&digits).map(|(&(mask, value), words)| {
        let sign = match value.cmp(&0) {
            Less => IntegerSign::Negative,
            Equal => IntegerSign::Zero,
            Greater => IntegerSign::Positive,
        };
        let length = if value == 0 { 0 } else if words[1] == 0 { 1 } else { 2 };
        (mask, field_integer(sign, &words[..length], CANCEL).unwrap())
    }).collect();
    let refs: Vec<_> = values.iter().map(|(mask, value)| (*mask, value)).collect();
    w.row(&refs).unwrap()
}

fn coordinate(constant: usize, weight: usize, radicand: usize, denominator: usize) -> AlgebraicCoordinateFormula {
    AlgebraicCoordinateFormula { numerator: RadicalExpression { constant, weight, radicand }, denominator }
}

#[test]
fn original_scale_capsules_have_true_eighth_degree_lower_intersection() {
    let k: i64 = 1_000_000;
    let d = field_integer(IntegerSign::Positive, &[2], CANCEL).unwrap();
    let e = field_integer(IntegerSign::Positive, &[5], CANCEL).unwrap();
    let roots = [&d, &e];
    let rows = 128;
    let width = 64;
    let mut words = vec![0; RadicalWorkspace::words(rows, roots.len(), width).unwrap()];
    let mut w = RadicalWorkspace::new(&mut words, rows, &roots, width, CANCEL).unwrap();
    let zero = w.integer(0).unwrap();
    let one = w.integer(1).unwrap();
    let cap_a = row(&mut w, &[(0, 3*k*k), (1, 2*k*k)]);
    let cap_b = row(&mut w, &[(0, 6*k*k), (2, 2*k*k)]);
    let center_b = row(&mut w, &[(0, 4*k)]);
    let AlgebraicPair::Two([lower, upper]) =
        intersect_algebraic_carriers(&mut w, Circle([zero, zero, cap_a]), Circle([center_b, zero, cap_b])).unwrap()
    else {
        panic!("两条外扩端帽的载圆应横截");
    };
    // 取源尺度的独立闭式解。y² 的二次域共轭之一为负，且四个共轭互异，
    // 因而 y² 生成整个四次底域，y 的次数严格为八。
    let eight = w.integer(8).unwrap();
    let minus_one = w.integer(-1).unwrap();
    let x = row(&mut w, &[(0, 13*k), (1, 2*k), (2, -2*k)]);
    let delta = row(&mut w, &[(0, -5*k*k), (1, 76*k*k), (2, 52*k*k), (3, 8*k*k)]);
    let expected = AlgebraicPointFormula([
        coordinate(x, zero, zero, eight),
        coordinate(zero, minus_one, delta, eight),
    ]);
    assert_eq!(algebraic_point_cmp(&mut w, lower, expected).unwrap(), Equal);
    assert_eq!(algebraic_point_cmp(&mut w, lower, upper).unwrap(), Less);
    // 这些严界使 x−y>0、8k−2x+y>0，落实两条有限半圆的端帽侧。
    for (axis, low, high) in [(0, k, 2*k), (1, -3*k, 0)] {
        let low = row(&mut w, &[(0, low)]);
        let high = row(&mut w, &[(0, high)]);
        assert_eq!(algebraic_coordinate_cmp(&mut w, lower.0[axis], coordinate(low, zero, zero, one)).unwrap(), Greater);
        assert_eq!(algebraic_coordinate_cmp(&mut w, lower.0[axis], coordinate(high, zero, zero, one)).unwrap(), Less);
    }
}

#[test]
fn cross_root_comparison_retains_true_equalities_and_positive_nonunits() {
    let data = [[2], [8], [5], [20]];
    let roots = data.each_ref().map(|d| field_integer(IntegerSign::Positive, d, CANCEL).unwrap());
    let roots = roots.each_ref();
    let rows = 100;
    let width = 16;
    let mut words = vec![0; RadicalWorkspace::words(rows, roots.len(), width).unwrap()];
    let mut w = RadicalWorkspace::new(&mut words, rows, &roots, width, CANCEL).unwrap();
    let zero = w.integer(0).unwrap();
    let one = w.integer(1).unwrap();
    let base = row(&mut w, &[(1, 2), (4, 2)]);
    let equal = row(&mut w, &[(2, 1), (8, 1)]);
    let denominator = w.add(base, equal).unwrap();
    assert_eq!(w.sign(denominator).unwrap(), Greater);
    let numerator = w.add(equal, equal).unwrap();
    assert_eq!(algebraic_coordinate_cmp(
        &mut w, coordinate(numerator, zero, zero, denominator), coordinate(one, zero, zero, one),
    ).unwrap(), Equal);
    // 两个外根的有理根内数分别是 8 和 2，内外两层化简可同时产生等号。
    let eight = w.integer(8).unwrap();
    let two = w.integer(2).unwrap();
    let left = coordinate(base, one, eight, one);
    let right = coordinate(equal, two, two, one);
    assert_eq!(algebraic_coordinate_cmp(&mut w, left, right).unwrap(), Equal);
}

#[test]
fn rational_axes_preserve_tangency_parallel_and_coincidence() {
    let rows = 128;
    let width = 8;
    let mut words = vec![0; RadicalWorkspace::words(rows, 0, width).unwrap()];
    let mut w = RadicalWorkspace::new(&mut words, rows, &[], width, CANCEL).unwrap();
    let zero = w.integer(0).unwrap();
    let one = w.integer(1).unwrap();
    let two = w.integer(2).unwrap();
    let neg = w.integer(-1).unwrap();
    let line = Line([one, zero, one]);
    let circle = Circle([zero, zero, one]);
    assert!(matches!(intersect_algebraic_carriers(&mut w, line, circle).unwrap(), AlgebraicPair::One(_)));
    assert!(matches!(intersect_algebraic_carriers(&mut w, Line([one, zero, two]), circle).unwrap(), AlgebraicPair::Empty));
    assert!(matches!(intersect_algebraic_carriers(&mut w, line, Line([one, zero, two])).unwrap(), AlgebraicPair::Empty));
    assert!(matches!(intersect_algebraic_carriers(&mut w, line, Line([neg, zero, neg])).unwrap(), AlgebraicPair::Coincident));
    assert!(matches!(intersect_algebraic_carriers(&mut w, circle, Circle([zero, zero, two])).unwrap(), AlgebraicPair::Empty));
}
