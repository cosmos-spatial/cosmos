//! 四位许可、六初始化长度及完整容量检查，准确IIV且六片保持。
use crate::{
    IntegerSign, NaturalCapacity, integer_from_parts, natural_from_canonical_limbs,
    normalize_rational,
};
use cosmos_foundation::{CancellationToken, ErrorCode, Result};
fn code<T>(v: Result<T>) {
    match v {
        Err(e) => {
            assert_eq!(e.code, ErrorCode::InternalInvariantViolation);
            assert_eq!((e.stage, e.input_index), (None, None));
        }
        Ok(_) => panic!("必须IIV"),
    }
}
#[test]
fn four_bit_permissions_and_six_lengths_reject_before_any_write() {
    let n = integer_from_parts(
        IntegerSign::Positive,
        natural_from_canonical_limbs(&[2], CancellationToken::empty()).unwrap(),
        CancellationToken::empty(),
    )
    .unwrap();
    let d = integer_from_parts(
        IntegerSign::Positive,
        natural_from_canonical_limbs(&[8], CancellationToken::empty()).unwrap(),
        CancellationToken::empty(),
    )
    .unwrap();
    for bad in 0..10 {
        let nc = NaturalCapacity::for_max_bits(if bad == 0 { 1 } else { 2 }).unwrap();
        let dc = NaturalCapacity::for_max_bits(if bad == 1 { 3 } else { 4 }).unwrap();
        let gc = NaturalCapacity::for_max_bits(if bad == 2 { 3 } else { 4 }).unwrap();
        let sc = NaturalCapacity::for_max_bits(if bad == 3 { 4 } else { 5 }).unwrap();
        let mut qn = [91];
        let mut qd = [92];
        let mut g = [93];
        let mut x = [94];
        let mut y = [95];
        let mut z = [96];
        code(normalize_rational(
            &n,
            &d,
            &mut qn[..if bad == 4 { 0 } else { 1 }],
            &mut qd[..if bad == 5 { 0 } else { 1 }],
            &mut g[..if bad == 6 { 0 } else { 1 }],
            &mut x[..if bad == 7 { 0 } else { 1 }],
            &mut y[..if bad == 8 { 0 } else { 1 }],
            &mut z[..if bad == 9 { 0 } else { 1 }],
            &nc,
            &dc,
            &gc,
            &sc,
            CancellationToken::empty(),
        ));
        assert_eq!(
            (qn, qd, g, x, y, z),
            ([91], [92], [93], [94], [95], [96]),
            "前件={bad}"
        );
    }
}
#[test]
fn larger_capacity_requires_full_initialization_and_simultaneous_failure_keeps_all_slots() {
    let n = integer_from_parts(
        IntegerSign::Positive,
        natural_from_canonical_limbs(&[2], CancellationToken::empty()).unwrap(),
        CancellationToken::empty(),
    )
    .unwrap();
    let d = integer_from_parts(
        IntegerSign::Positive,
        natural_from_canonical_limbs(&[8], CancellationToken::empty()).unwrap(),
        CancellationToken::empty(),
    )
    .unwrap();
    let nc = NaturalCapacity::for_max_bits(33).unwrap();
    let dc = NaturalCapacity::for_max_bits(4).unwrap();
    let gc = NaturalCapacity::for_max_bits(4).unwrap();
    let sc = NaturalCapacity::for_max_bits(5).unwrap();
    let small = NaturalCapacity::for_max_bits(1).unwrap();
    let mut qn = [91];
    let mut qd = [92];
    let mut g = [93];
    let mut x = [94];
    let mut y = [95];
    let mut z = [96];
    code(normalize_rational(
        &n,
        &d,
        &mut qn,
        &mut qd,
        &mut g,
        &mut x,
        &mut y,
        &mut z,
        &nc,
        &dc,
        &gc,
        &sc,
        CancellationToken::empty(),
    ));
    code(normalize_rational(
        &n,
        &d,
        &mut qn[..0],
        &mut qd[..0],
        &mut g[..0],
        &mut x[..0],
        &mut y[..0],
        &mut z[..0],
        &small,
        &small,
        &small,
        &small,
        CancellationToken::empty(),
    ));
    assert_eq!((qn, qd, g, x, y, z), ([91], [92], [93], [94], [95], [96]));
}
