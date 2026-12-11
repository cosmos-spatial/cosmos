//! 区分合数模语义与零、候选拒绝及低次覆盖。

use cosmos_foundation::CancellationToken;
use cosmos_numeric::{field_integer, natural_from_canonical_limbs, IntegerSign};
use cosmos_polynomial::{Polynomial, Workspace, modular_multiply};

const CANCEL: CancellationToken<'static> = CancellationToken::empty();
const WIDTH: usize = 12;

fn polynomial<'a>(data: &'a mut [u32], coefficients: &[i64], width: usize) -> Polynomial<'a> {
    let mut poly = Polynomial::new(data, coefficients.len(), width, CANCEL).unwrap();
    for (i, &c) in coefficients.iter().enumerate() {
        let mag = c.unsigned_abs();
        let limbs = [mag as u32, (mag >> 32) as u32];
        let n = if limbs[1] != 0 { 2 } else { usize::from(limbs[0] != 0) };
        let sign = if c < 0 { IntegerSign::Negative } else if c > 0 { IntegerSign::Positive } else { IntegerSign::Zero };
        poly.set(i, &field_integer(sign, &limbs[..n], CANCEL).unwrap(), CANCEL).unwrap();
    }
    poly
}

fn expect_integer(poly: &Polynomial<'_>, i: usize, value: u32) {
    let c = poly.coefficient(i, CANCEL).unwrap();
    assert_eq!(c.denominator().limbs(), [1]);
    if value == 0 {
        assert_eq!(c.numerator().magnitude().limbs(), []);
    } else {
        assert_eq!(c.numerator().magnitude().limbs(), [value]);
        assert!(matches!(c.numerator().sign(), IntegerSign::Positive));
    }
}

#[test]
fn multiply_in_composite_ring() {
    let mut a = [0; 80];
    let mut f = [0; 80];
    let mut work = [0; 960];
    let mut out = [0; 80];
    let a = polynomial(&mut a, &[3, 2], WIDTH);
    let f = polynomial(&mut f, &[1, 0, 1], WIDTH);
    let m = natural_from_canonical_limbs(&[8], CANCEL).unwrap();
    let mut ws = Workspace::new(&mut work, WIDTH, 48, CANCEL).unwrap();
    let product = modular_multiply(&a, &a, &f, &m, &mut out, &mut ws).unwrap();
    assert_eq!(product.len(CANCEL).unwrap(), 2);
    expect_integer(&product, 0, 5);
    expect_integer(&product, 1, 4);
}

#[test]
fn modular_power_reads_bits_beyond_u64() {
    use cosmos_polynomial::modular_power;
    // X 有阶 3，2^64+1 ≡ 2 (mod 3)。仅使用低 64 位会得到 X。
    let mut a = [0; 80];
    let mut f = [0; 104];
    let mut work = [0; 960];
    let mut out = [0; 300];
    let a = polynomial(&mut a, &[0, 1], WIDTH);
    let f = polynomial(&mut f, &[-1, 0, 0, 1], WIDTH);
    let e = natural_from_canonical_limbs(&[1, 0, 1], CANCEL).unwrap();
    let m = natural_from_canonical_limbs(&[8], CANCEL).unwrap();
    let mut ws = Workspace::new(&mut work, WIDTH, 48, CANCEL).unwrap();
    let result = modular_power(&a, &e, &f, &m, &mut out, &mut ws).unwrap();
    assert_eq!(result.len(CANCEL).unwrap(), 3);
    expect_integer(&result, 0, 0);
    expect_integer(&result, 1, 0);
    expect_integer(&result, 2, 1);
}

#[test]
fn exact_rectangular_rational_identity_checks_every_coefficient() {
    use cosmos_numeric::{RationalRef, integer_from_parts, natural_gcd_capacity};
    use cosmos_polynomial::{ProductTerm, Rectangle, check_identity};
    let mut buffer = [0; 2 * (2 * WIDTH + 2)];
    let mut a = Polynomial::new(&mut buffer, 2, WIDTH, CANCEL).unwrap();
    let n = natural_from_canonical_limbs(&[1], CANCEL).unwrap();
    let d = natural_from_canonical_limbs(&[2], CANCEL).unwrap();
    let (cap, scratch) = natural_gcd_capacity(&n, &d).unwrap();
    let n = integer_from_parts(IntegerSign::Positive, n, CANCEL).unwrap();
    let [mut g, mut x, mut y, mut r] = [[0; 4]; 4];
    let half = RationalRef::check_reduced_parts(n, d, [&mut g, &mut x, &mut y, &mut r], &cap, &scratch, CANCEL).unwrap();
    a.set(0, &half, CANCEL).unwrap();
    a.set(1, &half, CANCEL).unwrap();
    let mut b = [0; 80];
    let b = polynomial(&mut b, &[-2, 2], WIDTH);
    let mut c_data = [0; 104];
    let mut c = polynomial(&mut c_data, &[1, 1, -1, -1], WIDTH);
    let term = ProductTerm {
        left: Rectangle::new(&a, 2, 1, CANCEL).unwrap(),
        right: Rectangle::new(&b, 1, 2, CANCEL).unwrap(),
        subtract: false,
    };
    let mut output = [0; 104];
    let mut work = [0; 960];
    let mut ws = Workspace::new(&mut work, WIDTH, 48, CANCEL).unwrap();
    let terms = [term];
    assert!(check_identity(Rectangle::new(&c, 2, 2, CANCEL).unwrap(), &terms, &mut output, &mut ws).unwrap());
    c.set(3, &field_integer(IntegerSign::Zero, &[], CANCEL).unwrap(), CANCEL).unwrap();
    assert!(!check_identity(Rectangle::new(&c, 2, 2, CANCEL).unwrap(), &terms, &mut output, &mut ws).unwrap());
}

#[test]
fn monic_integer_and_modular_quotients_preserve_identity() {
    use cosmos_polynomial::{add, derivative, div_rem_monic, modular_div_rem_monic, multiply, subtract};
    let mut a = [0; 130];
    let mut b = [0; 78];
    let mut divide_out = [0; 208];
    let mut modulo_out = [0; 208];
    let mut out_0 = [0; 130];
    let mut out_1 = [0; 130];
    let mut out_2 = [0; 130];
    let mut out_3 = [0; 130];
    let mut work = [0; 960];
    let mut ws = Workspace::new(&mut work, WIDTH, 48, CANCEL).unwrap();
    let a = polynomial(&mut a, &[1, 2, 0, -2, 1], WIDTH);
    let b = polynomial(&mut b, &[-1, 0, 1], WIDTH);
    let (q, r) = div_rem_monic(&a, &b, &mut divide_out, &mut ws).unwrap();
    expect_integer(&q, 0, 1);
    expect_integer(&q, 2, 1);
    expect_integer(&r, 0, 2);
    assert_eq!(r.len(CANCEL).unwrap(), 1);
    let product = multiply(&q, &b, &mut out_0, &mut ws).unwrap();
    let sum = add(&product, &r, &mut out_1, &mut ws).unwrap();
    let result = subtract(&sum, &a, &mut out_2, &mut ws).unwrap();
    assert!(result.is_zero(CANCEL).unwrap());

    let m = natural_from_canonical_limbs(&[8], CANCEL).unwrap();
    let (q, r) = modular_div_rem_monic(&a, &b, &m, &mut modulo_out, &mut ws).unwrap();
    expect_integer(&q, 0, 1);
    expect_integer(&q, 1, 6);
    expect_integer(&q, 2, 1);
    expect_integer(&r, 0, 2);
    let d = derivative(&a, &mut out_3, &mut ws).unwrap();
    expect_integer(&d, 0, 2);
    expect_integer(&d, 1, 0);
    expect_integer(&d, 3, 4);
    assert!(matches!(d.coefficient(2, CANCEL).unwrap().numerator().sign(), IntegerSign::Negative));
}

#[test]
fn empty_rectangle_extents_do_not_inflate_identity_storage() {
    use cosmos_polynomial::{ProductTerm, Rectangle, check_identity};
    let zero = Polynomial::new(&mut [], 0, WIDTH, CANCEL).unwrap();
    let mut input = [0; 2 * WIDTH + 2];
    let one = polynomial(&mut input, &[1], WIDTH);
    let mut work = [0; 960];
    let mut output = [0; 2 * WIDTH + 2];
    let mut ws = Workspace::new(&mut work, WIDTH, 48, CANCEL).unwrap();
    let product = |subtract| ProductTerm {
        left: Rectangle::new(&one, 1, 1, CANCEL).unwrap(),
        right: Rectangle::new(&one, 1, 1, CANCEL).unwrap(),
        subtract,
    };
    let terms = [product(false), product(true)];
    for (x, z) in [(0, usize::MAX), (usize::MAX, 0)] {
        let p0 = Rectangle::new(&zero, x, z, CANCEL).unwrap();
        assert!(check_identity(p0, &terms, &mut output, &mut ws).unwrap());
    }
}
