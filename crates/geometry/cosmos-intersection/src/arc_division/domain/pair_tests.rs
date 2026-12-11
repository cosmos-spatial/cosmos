use super::{circle_pairs::visit_circle_pairs, root_order::RootOrder, trial::candidate};
use crate::RationalCircleInput;
use cosmos_foundation::CancellationToken;
use cosmos_numeric::{
    FieldStorage, IntegerSign, RationalRef, field_integer, quadratic_comparison_capacity,
};
use cosmos_polynomial::{Polynomial, Workspace, low_degree_candidates};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn source<'a>(words: &'a mut [u32], coefficients: &[i32]) -> Polynomial<'a> {
    let mut h = Polynomial::new(words, coefficients.len(), 2, TOKEN).unwrap();
    for (i, value) in coefficients.iter().enumerate() {
        let word = [value.unsigned_abs()];
        let sign = if *value == 0 {
            IntegerSign::Zero
        } else if *value > 0 {
            IntegerSign::Positive
        } else {
            IntegerSign::Negative
        };
        let actual = if *value == 0 { &[][..] } else { &word[..] };
        h.set(i, &field_integer(sign, actual, TOKEN).unwrap(), TOKEN)
            .unwrap();
    }
    h
}

fn small(value: &RationalRef<'_, '_>) -> i32 {
    assert_eq!(value.denominator().limbs(), [1]);
    let n = value
        .numerator()
        .magnitude()
        .limbs()
        .first()
        .copied()
        .unwrap_or(0) as i32;
    if matches!(value.numerator().sign(), IntegerSign::Negative) {
        -n
    } else {
        n
    }
}

#[test]
fn circle_search_matches_both_signs_of_four_and_includes_zero_once() {
    // X 根是 0、3、5。Y 根是 0、±4、±5，因子输出顺序与真实顺序可以不同。
    let mut raw_x = [0; 64];
    let mut raw_y = [0; 64];
    let x = source(&mut raw_x, &[0, 15, -8, 1]);
    let y = source(&mut raw_y, &[0, 400, 0, -41, 0, 1]);
    let mut poly = [0; 640];
    let mut ws = Workspace::new(&mut poly, 16, 32, TOKEN).unwrap();
    let mut x_store = [0; 4096];
    let mut y_store = [0; 4096];
    let x = low_degree_candidates(&x, 31, &mut x_store, &mut ws).unwrap();
    let y = low_degree_candidates(&y, 31, &mut y_store, &mut ws).unwrap();
    let mut fields = [0; 80];
    let mut field = FieldStorage::from_buffer(&mut fields, [4; 6], 4).unwrap();
    let cap = quadratic_comparison_capacity(12).unwrap();
    let mut comparison = [0; 4096];
    let mut order = RootOrder {
        buffer: &mut comparison,
        capacity: &cap,
        cancel: TOKEN,
    };
    let rho = field_integer(IntegerSign::Positive, &[25], TOKEN).unwrap();
    let mut targets = [(0, -5), (0, 5), (3, -4), (3, 4), (5, 0)].map(|pair| Some(pair));
    let stop = visit_circle_pairs(
        x.roots(),
        y.roots(),
        &rho,
        &mut [0; 5],
        &mut field,
        &mut order,
        |x, y, _| {
            let pair = Some((small(&x.center), small(&y.center)));
            assert!(x.radicand.is_none() && y.radicand.is_none());
            *targets
                .iter_mut()
                .find(|p| **p == pair)
                .expect("圆上的根组合恰命中一次") = None;
            Ok(false)
        },
    )
    .unwrap();
    assert!(!stop && targets.iter().all(Option::is_none));
}

#[test]
fn square_roots_of_two_and_three_hit_circle_but_fail_shared_domain() {
    let mut raw_x = [0; 64];
    let mut raw_y = [0; 64];
    let x = source(&mut raw_x, &[-2, 0, 1]);
    let y = source(&mut raw_y, &[-3, 0, 1]);
    let mut poly = [0; 320];
    let mut ws = Workspace::new(&mut poly, 8, 16, TOKEN).unwrap();
    let mut x_store = [0; 2048];
    let mut y_store = [0; 2048];
    let x = low_degree_candidates(&x, 31, &mut x_store, &mut ws).unwrap();
    let y = low_degree_candidates(&y, 31, &mut y_store, &mut ws).unwrap();
    let mut fields = [0; 80];
    let mut trial = [0; 80];
    let mut field = FieldStorage::from_buffer(&mut fields, [4; 6], 4).unwrap();
    let mut trial = FieldStorage::from_buffer(&mut trial, [4; 6], 4).unwrap();
    let cap = quadratic_comparison_capacity(12).unwrap();
    let mut comparison = [0; 4096];
    let mut order = RootOrder {
        buffer: &mut comparison,
        capacity: &cap,
        cancel: TOKEN,
    };
    let zero = field_integer(IntegerSign::Zero, &[], TOKEN).unwrap();
    let rho = field_integer(IntegerSign::Positive, &[5], TOKEN).unwrap();
    let circle = RationalCircleInput {
        h: &zero,
        k: &zero,
        radius_squared: &rho,
    };
    let mut hits = 0;
    let stop = visit_circle_pairs(
        x.roots(),
        y.roots(),
        &rho,
        &mut [0; 2],
        &mut field,
        &mut order,
        |x, y, _| {
            hits += 1;
            assert!(
                candidate(x, y, circle, &mut trial.slots, &mut trial.arithmetic, TOKEN)
                    .unwrap()
                    .is_none()
            );
            Ok(false)
        },
    )
    .unwrap();
    assert!(!stop);
    assert_eq!(hits, 4);
}
