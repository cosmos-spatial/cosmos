//! 有限独立数学期望，覆盖符号、唯一零、非平凡gcd、真实多字与共享输入。
use crate::{
    IntegerRef, IntegerSign, NaturalRef, integer_from_parts, natural_from_canonical_limbs,
    normalize_rational, rational_normalization_capacity,
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, Result};
fn integer<'a>(v: &'a [u32], sign: IntegerSign) -> IntegerRef<'a> {
    integer_from_parts(
        sign,
        natural_from_canonical_limbs(v, CancellationToken::empty()).unwrap(),
        CancellationToken::empty(),
    )
    .unwrap()
}
fn sign(v: IntegerSign) -> i128 {
    match v {
        IntegerSign::Zero => 0,
        IntegerSign::Positive => 1,
        IntegerSign::Negative => -1,
    }
}
fn code<T>(v: Result<T>, expected: ErrorCode) {
    match v {
        Err(e) => {
            assert_eq!(e.code, expected);
            assert_eq!((e.stage, e.input_index), (None, None));
        }
        Ok(_) => panic!("必须错误"),
    }
}
fn check(
    n: &[u32],
    ns: IntegerSign,
    d: &[u32],
    ds: IntegerSign,
    en: &[u32],
    es: IntegerSign,
    ed: &[u32],
) {
    let numerator = integer(n, ns);
    let denominator = integer(d, ds);
    let (nc, dc, gc, sc) = rational_normalization_capacity(&numerator, &denominator).unwrap();
    let mut qn = std::vec![u32::MAX;nc.limb_capacity()];
    let mut qd = std::vec![u32::MAX;dc.limb_capacity()];
    let mut g = std::vec![u32::MAX;gc.limb_capacity()];
    let mut x = std::vec![u32::MAX;sc.limb_capacity()];
    let mut y = x.clone();
    let mut z = x.clone();
    let result = normalize_rational(
        &numerator,
        &denominator,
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
    )
    .unwrap();
    assert_eq!(sign(result.numerator().sign()), sign(es));
    assert_eq!(result.numerator().magnitude().limbs(), en);
    assert_eq!(result.denominator().limbs(), ed);
}
#[test]
fn signs_unique_zero_and_nontrivial_gcd_match_independent_cross_equations() {
    for (n, d, en, ed) in [
        (-2_i128, -8_i128, 1_i128, 4_i128),
        (2, -8, -1, 4),
        (-2, 8, -1, 4),
        (2, 8, 1, 4),
        (0, -8, 0, 1),
        (0, 8, 0, 1),
        (6, 15, 2, 5),
    ] {
        assert_eq!(n * ed, en * d);
        assert!(ed > 0);
        let nb = if n == 0 {
            std::vec![]
        } else {
            std::vec![n.unsigned_abs() as u32]
        };
        let db = [d.unsigned_abs() as u32];
        let eb = if en == 0 {
            std::vec![]
        } else {
            std::vec![en.unsigned_abs() as u32]
        };
        let e = [ed as u32];
        check(
            &nb,
            if n == 0 {
                IntegerSign::Zero
            } else if n < 0 {
                IntegerSign::Negative
            } else {
                IntegerSign::Positive
            },
            &db,
            if d < 0 {
                IntegerSign::Negative
            } else {
                IntegerSign::Positive
            },
            &eb,
            if en == 0 {
                IntegerSign::Zero
            } else if en < 0 {
                IntegerSign::Negative
            } else {
                IntegerSign::Positive
            },
            &e,
        );
        if n == 6 {
            assert_eq!(6 % 3, 0);
            assert_eq!(15 % 3, 0);
            assert_eq!((6 / 3, 15 / 3), (2, 5));
        }
        assert_eq!(db, [d.unsigned_abs() as u32]);
    }
}
#[test]
fn true_multiword_powers_and_readonly_alias_preserve_inputs() {
    let n = [0, 0, 0, 0, 0, 1];
    let d = [0, 0, 0, 0, 0, 4];
    check(
        &n,
        IntegerSign::Negative,
        &d,
        IntegerSign::Negative,
        &[1],
        IntegerSign::Positive,
        &[4],
    );
    assert_eq!(n, [0, 0, 0, 0, 0, 1]);
    assert_eq!(d, [0, 0, 0, 0, 0, 4]);
    let shared = [15];
    check(
        &shared,
        IntegerSign::Negative,
        &shared,
        IntegerSign::Negative,
        &[1],
        IntegerSign::Positive,
        &[1],
    );
    assert_eq!(shared, [15]);
}

#[test]
fn copied_zero_unit_and_multiword_coprime_preserve_values_and_private_tails() {
    // 2^160 + 1 与 2^160 之差为一。符号分别由原分子、分母组合得出。
    let near = [1, 0, 0, 0, 0, 1];
    let power = [0, 0, 0, 0, 0, 1];
    for (n, ns, d, en, es, ed, skip_gcd) in [
        (&[][..], IntegerSign::Zero, &power[..], &[][..], IntegerSign::Zero, &[1][..], true),
        (&near[..], IntegerSign::Negative, &[1][..], &near[..], IntegerSign::Positive, &[1][..], true),
        (&near[..], IntegerSign::Positive, &power[..], &near[..], IntegerSign::Negative, &power[..], false),
    ] {
        let n = integer(n, ns);
        let d = integer(d, IntegerSign::Negative);
        let (nc, dc, gc, sc) = rational_normalization_capacity(&n, &d).unwrap();
        let mut qn = [79; 12];
        let mut qd = [79; 12];
        let mut g = [79; 12];
        let mut x = [79; 12];
        let mut y = [79; 12];
        let mut z = [79; 12];
        let result = normalize_rational(&n, &d, &mut qn, &mut qd, &mut g, &mut x, &mut y, &mut z,
            &nc, &dc, &gc, &sc, CancellationToken::empty()).unwrap();
        assert_eq!(sign(result.numerator().sign()), sign(es));
        assert_eq!(result.numerator().magnitude().limbs(), en);
        assert_eq!(result.denominator().limbs(), ed);
        assert!(qn[en.len()..].iter().all(|&word| word == 79));
        assert!(qd[ed.len()..].iter().all(|&word| word == 79));
        if skip_gcd {
            assert_eq!([g, x, y, z], [[79; 12]; 4]);
        } else {
            assert_eq!(g[0], 1);
        }
        let too_short = &mut z[..sc.limb_capacity() - 1];
        let before = (qn, qd, g, x, y);
        code(normalize_rational(&n, &d, &mut qn, &mut qd, &mut g, &mut x, &mut y, too_short,
            &nc, &dc, &gc, &sc, CancellationToken::empty()), ErrorCode::InternalInvariantViolation);
        assert_eq!((qn, qd, g, x, y), before);
    }
}
#[test]
fn denominator_zero_and_precancel_never_write_or_form_rational() {
    for n in [&[][..], &[2][..]] {
        let numerator = integer(
            n,
            if n.is_empty() {
                IntegerSign::Zero
            } else {
                IntegerSign::Positive
            },
        );
        let denominator = integer(&[], IntegerSign::Zero);
        let c = crate::NaturalCapacity::for_max_bits(5).unwrap();
        let mut qn = [91];
        let mut qd = [92];
        let mut g = [93];
        let mut x = [94];
        let mut y = [95];
        let mut z = [96];
        code(
            rational_normalization_capacity(&numerator, &denominator),
            ErrorCode::InternalInvariantViolation,
        );
        code(
            normalize_rational(
                &numerator,
                &denominator,
                &mut qn,
                &mut qd,
                &mut g,
                &mut x,
                &mut y,
                &mut z,
                &c,
                &c,
                &c,
                &c,
                CancellationToken::empty(),
            ),
            ErrorCode::InternalInvariantViolation,
        );
        let state = CancellationState::new();
        state.request_cancel();
        code(
            normalize_rational(
                &numerator,
                &denominator,
                &mut qn,
                &mut qd,
                &mut g,
                &mut x,
                &mut y,
                &mut z,
                &c,
                &c,
                &c,
                &c,
                state.token(),
            ),
            ErrorCode::Cancelled,
        );
        assert_eq!((qn, qd, g, x, y, z), ([91], [92], [93], [94], [95], [96]));
    }
}
#[test]
fn exact_helper_checks_actual_nonzero_remainder_and_zero_dirty_path() {
    let five = natural_from_canonical_limbs(&[5], CancellationToken::empty()).unwrap();
    let two = natural_from_canonical_limbs(&[2], CancellationToken::empty()).unwrap();
    let q = crate::NaturalCapacity::for_max_bits(3).unwrap();
    let r = crate::NaturalCapacity::for_max_bits(3).unwrap();
    let mut qo = [u32::MAX];
    let mut ro = [u32::MAX];
    code(
        crate::rational_exact::exact_rational_quotient(
            &five,
            &two,
            &mut qo,
            &mut ro,
            &q,
            &r,
            CancellationToken::empty(),
        ),
        ErrorCode::InternalInvariantViolation,
    );
    let zero = natural_from_canonical_limbs(&[], CancellationToken::empty()).unwrap();
    let mut qo = [u32::MAX];
    let mut ro = [u32::MAX];
    let value: NaturalRef<'_> = crate::rational_exact::exact_rational_quotient(
        &zero,
        &two,
        &mut qo,
        &mut ro,
        &q,
        &r,
        CancellationToken::empty(),
    )
    .unwrap();
    assert!(value.limbs().is_empty());
}
