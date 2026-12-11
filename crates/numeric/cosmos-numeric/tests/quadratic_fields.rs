#[allow(dead_code)]
mod rational_operations_support;

use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_numeric::{
    FieldStorage, IntegerSign, QuadraticRoot, RationalSlot, field_integer, multiradical_sign,
    quadratic_main_sqrt, same_rational,
};
use core::cmp::Ordering::{Equal, Greater, Less};
use rational_operations_support::{Input, assert_parts};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();
const FILL: u32 = 0x12345678;

#[test]
fn real_sign_handles_related_repeated_and_nearby_roots() {
    let mut raw = [
        (0, 1),
        (1, 1),
        (-1, 1),
        (-2, 1),
        (2, 1),
        (3, 1),
        (6, 1),
        (8, 1),
    ]
    .map(|(n, d)| Input::small(n, d));
    let [zero, one, neg, minus_two, two, three, six, eight] = raw.each_mut().map(Input::view);
    let mut near = Input::new(&[1, 0, 0, 0, 2], IntegerSign::Positive, &[0, 0, 0, 0, 1]);
    let near = near.view();
    let mut buffer = vec![FILL; FieldStorage::<13>::words([20; 13], 28).unwrap()];
    let mut scratch = FieldStorage::from_buffer(&mut buffer, [20; 13], 28).unwrap();
    assert_eq!(
        multiradical_sign(&[], &[&neg], &mut scratch, TOKEN).unwrap(),
        Less
    );
    assert_eq!(
        multiradical_sign(
            &[&two, &eight],
            &[&zero, &minus_two, &one, &zero],
            &mut scratch,
            TOKEN
        )
        .unwrap(),
        Equal
    );
    assert_eq!(
        multiradical_sign(
            &[&two, &three, &six],
            &[&zero, &zero, &zero, &one, &neg, &zero, &zero, &zero],
            &mut scratch,
            TOKEN
        )
        .unwrap(),
        Equal
    );
    // 展开 (√2√3−√6)(1+√2)(1+√3)，八项均非零，实值恰为零。
    let seven = field_integer(IntegerSign::Positive, &[7], TOKEN).unwrap();
    for (constant, expected) in [(&six, Equal), (&seven, Greater)] {
        assert_eq!(
            multiradical_sign(
                &[&two, &three, &six],
                &[constant, &three, &two, &one, &neg, &neg, &neg, &neg],
                &mut scratch,
                TOKEN
            )
            .unwrap(),
            expected
        );
    }
    assert_eq!(
        multiradical_sign(
            &[&two, &two],
            &[&zero, &one, &neg, &zero],
            &mut scratch,
            TOKEN
        )
        .unwrap(),
        Equal
    );
    assert_eq!(
        multiradical_sign(
            &[&two, &near],
            &[&zero, &neg, &one, &zero],
            &mut scratch,
            TOKEN
        )
        .unwrap(),
        Greater
    );
}

#[test]
fn short_multiradical_and_requested_cancel_remain_errors() {
    let mut source = [(1, 1), (-1, 1), (2, 1), (0, 1)].map(|(n, d)| Input::small(n, d));
    let [one, negative, two, zero] = source.each_mut().map(Input::view);
    let mut buf = [];
    let mut scratch = FieldStorage::from_buffer(&mut buf, [0; 13], 0).unwrap();
    // 同号分支不写平方差表或八个自然数工作槽。
    assert_eq!(
        multiradical_sign(&[&two], &[&one, &one], &mut scratch, TOKEN).unwrap(),
        Greater
    );
    assert_eq!(
        multiradical_sign(&[&two], &[&one, &negative], &mut scratch, TOKEN)
            .unwrap_err()
            .code,
        ErrorCode::RepresentationCapacityExceeded
    );
    assert_eq!(
        multiradical_sign(&[&zero], &[&one, &negative], &mut scratch, TOKEN)
            .unwrap_err()
            .code,
        ErrorCode::ContractMismatch
    );
    let cancel = CancellationState::new();
    cancel.request_cancel();
    assert_eq!(
        multiradical_sign(&[&two], &[&one, &negative], &mut scratch, cancel.token())
            .unwrap_err()
            .code,
        ErrorCode::Cancelled
    );
}

#[test]
fn quadratic_root_classifies_principal_sign_and_domain() {
    use IntegerSign::{Negative, Positive, Zero};
    let mut d = Input::small(2, 1);
    let d = d.view();
    let mut buffer = vec![FILL; FieldStorage::<10>::words([3; 10], 4).unwrap()];
    let mut scratch = FieldStorage::from_buffer(&mut buffer, [3; 10], 4).unwrap();
    for (u, v, expected) in [
        (3, -2, Some((-1, 1))),
        (3, 2, Some((1, 1))),
        (4, 0, Some((2, 0))),
        (8, 0, Some((0, 2))),
        (0, 0, Some((0, 0))),
        (9, 6, None),
        (3, 0, None),
        (-1, 1, None),
    ] {
        let (mut u, mut v) = (Input::small(u, 1), Input::small(v, 1));
        let mut values = [[FILL; 3]; 4];
        let result = quadratic_main_sqrt(
            &d,
            &u.view(),
            &v.view(),
            outputs(&mut values),
            &mut scratch,
            TOKEN,
        )
        .unwrap();
        match (result, expected) {
            (QuadraticRoot::InField { rational, radical }, Some((r, s))) => {
                for (actual, expected) in [(rational, r), (radical, s)] {
                    let sign = if expected == 0 {
                        Zero
                    } else if expected < 0 {
                        Negative
                    } else {
                        Positive
                    };
                    let n = [i32::unsigned_abs(expected)];
                    assert_parts(&actual, if expected == 0 { &[] } else { &n }, sign, &[1]);
                }
            }
            (QuadraticRoot::OutsideField, None) => assert_eq!(values, [[FILL; 3]; 4]),
            _ => panic!("主平方根分类不符"),
        }
    }
    for (u, v) in [(-3, 2), (2, -2), (0, -1), (-1, 0)] {
        let (mut u, mut v) = (Input::small(u, 1), Input::small(v, 1));
        let mut values = [[FILL; 3]; 4];
        assert!(matches!(
            quadratic_main_sqrt(
                &d,
                &u.view(),
                &v.view(),
                outputs(&mut values),
                &mut scratch,
                TOKEN
            )
            .unwrap(),
            QuadraticRoot::NoRealRoot
        ));
        assert_eq!(values, [[FILL; 3]; 4]);
    }
}

#[test]
fn quadratic_root_reads_and_writes_beyond_native_integer_width() {
    use IntegerSign::Positive;
    let mut buffer = vec![FILL; FieldStorage::<10>::words([42; 10], 42).unwrap()];
    let mut scratch = FieldStorage::from_buffer(&mut buffer, [42; 10], 42).unwrap();
    // r=2^160+1，s=1，u=r²+2，v=2r。
    let d = field_integer(Positive, &[2], TOKEN).unwrap();
    let u = field_integer(Positive, &[3, 0, 0, 0, 0, 2, 0, 0, 0, 0, 1], TOKEN).unwrap();
    let v = field_integer(Positive, &[2, 0, 0, 0, 0, 2], TOKEN).unwrap();
    let r = field_integer(Positive, &[1, 0, 0, 0, 0, 1], TOKEN).unwrap();
    let mut words = [[FILL; 8]; 4];
    let value = quadratic_main_sqrt(&d, &u, &v, outputs(&mut words), &mut scratch, TOKEN).unwrap();
    let QuadraticRoot::InField { rational, radical } = value else {
        panic!("多字已知平方在域内");
    };
    scratch.arithmetic.r0.fill(0);
    assert!(same_rational(&rational, &r, TOKEN).unwrap());
    assert_parts(&radical, &[1], Positive, &[1]);
    assert_eq!(words[0][6..], [FILL; 2]);
}

#[test]
fn invalid_quadratic_domain_workspace_and_cancel_do_not_report_outside_field() {
    let word = |n| field_integer(IntegerSign::Positive, n, TOKEN).unwrap();
    let (one, two, four) = (word(&[1]), word(&[2]), word(&[4]));
    let mut buffer = [FILL; 28];
    let mut scratch = FieldStorage::from_buffer(&mut buffer, [1; 10], 1).unwrap();
    let mut empty = FieldStorage::from_buffer(&mut [], [0; 10], 0).unwrap();
    let mut values = [[FILL; 3]; 4];
    let cancel = CancellationState::new();
    cancel.request_cancel();
    for (d, token, work, error) in [
        (&four, TOKEN, &mut scratch, ErrorCode::ContractMismatch),
        (
            &two,
            TOKEN,
            &mut empty,
            ErrorCode::RepresentationCapacityExceeded,
        ),
    ] {
        assert_eq!(
            quadratic_main_sqrt(d, &one, &one, outputs(&mut values), work, token)
                .err()
                .unwrap()
                .code,
            error
        );
        assert_eq!(values, [[FILL; 3]; 4]);
    }
    assert_eq!(
        quadratic_main_sqrt(
            &two,
            &one,
            &one,
            outputs(&mut values),
            &mut scratch,
            cancel.token()
        )
        .err()
        .unwrap()
        .code,
        ErrorCode::Cancelled
    );
}

fn outputs<const N: usize>([rn, rd, sn, sd]: &mut [[u32; N]; 4]) -> [RationalSlot<'_>; 2] {
    [
        RationalSlot {
            numerator: rn,
            denominator: rd,
        },
        RationalSlot {
            numerator: sn,
            denominator: sd,
        },
    ]
}
