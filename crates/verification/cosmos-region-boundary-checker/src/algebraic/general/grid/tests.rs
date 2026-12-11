use super::*;
use crate::algebraic::general::numbers::Value;
use cosmos_intersection::algebraic_pair::AlgebraicCoordinateFormula;
use cosmos_numeric::RadicalExpression;

#[test]
fn exact_eighth_degree_rounding_when_fixed_bounds_cross_the_half() {
    let cancel = CancellationToken::empty();
    let fixed = 2 * GridArithmetic::control_bytes();
    let limit = 16 * 1024 * 1024;
    let ledger = ResourceLedger::new(0, fixed, limit, limit).unwrap();
    {
        let mut g = Geometry::new(&ledger, cancel).unwrap();
        let roots = [RationalInputLimbs { numerator: &[2], ..ONE }, RationalInputLimbs { numerator: &[3], ..ONE }];
        let eps = RationalInputLimbs { denominator: &[0, 1], ..ONE };
        let neg = RationalInputLimbs { sign: IntegerSign::Negative, ..eps };
        for (terms, expected) in [([ONE, eps, neg], 0), ([ONE, neg, eps], 1)] {
            // (1 ± (√2−√3)/2^32) 的正平方根再除以二。两值分列同一半格两侧。
            let input = g.numbers.append_two_roots(roots, terms, cancel).unwrap();
            let result: [Option<Value>; 1] = g.eval.construct(&mut g.numbers, [input], 20, |w, [v]| {
                let [zero, one, two] = [w.integer(0)?, w.integer(1)?, w.integer(2)?];
                let numerator = RadicalExpression { constant: zero, weight: one, radicand: v.numerator.constant };
                Ok([Some(AlgebraicCoordinateFormula { numerator, denominator: two })])
            }).unwrap();
            let value = g.numbers.get(result[0].unwrap()).unwrap();
            assert_eq!(value.root_count(), 2);
            let [low, high] = frozen_bounds(value).unwrap().unwrap();
            assert_eq!((round_fraction(low.into(), SCALE, 0, 1), round_fraction(high.into(), SCALE, 0, 1)),
                (Some(0), Some(1)));
            let mut grid = GridArithmetic::new(&ledger, cancel);
            assert_eq!(grid.round(GridScalar::General(AlgebraicScalarView(value)), 0, 1).unwrap(), expected);
        }
    }
    assert_eq!(ledger.snapshot().used, fixed);
    assert_eq!(ledger.snapshot().pending, 0);
    ledger.seal().unwrap();
}

#[test]
fn exact_grid_budget_failure_returns_actual_charge() {
    let fixed = GridArithmetic::control_bytes();
    let limit = fixed + 16;
    let ledger = ResourceLedger::new(0, fixed, limit, limit).unwrap();
    let cancel = CancellationToken::empty();
    {
        let mut grid = GridArithmetic::new(&ledger, cancel);
        let value = GridScalar::Compact(AlgebraicCoordinate::expression(0, 1, 2));
        assert_eq!(grid.round(value, 0, 1).unwrap_err().code, ErrorCode::BudgetExceeded);
    }
    let snapshot = ledger.snapshot();
    assert_eq!(snapshot.used, fixed);
    assert_eq!(snapshot.pending, 0);
    assert!(snapshot.high_water > fixed);
    ledger.seal().unwrap();
}
