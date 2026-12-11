use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_numeric::{
    IntegerSign, QuadraticBranch, QuadraticRef, RationalRef, RationalSlot, rational_separator_capacity,
    rational_square_capacity, strict_rational_separator,
};

#[allow(dead_code)]
mod rational_operations_support;
use rational_operations_support::Input;

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn radical<'a, 'n, 'd>(center: &'a RationalRef<'n, 'd>, root: &'a RationalRef<'n, 'd>, branch: QuadraticBranch) -> QuadraticRef<'a, 'n, 'd> {
    let (s, r, c) = rational_square_capacity(root).unwrap();
    QuadraticRef::irrational(center, branch, root, &mut vec![0; s.limb_capacity()], &mut vec![0; r.limb_capacity()],
        &mut vec![0; c.limb_capacity()], &s, &r, &c, TOKEN).unwrap()
}

fn value(value: &RationalRef<'_, '_>) -> (i128, i128) {
    let unpack = |words: &[u32]| words.iter().rev().fold(0_i128, |value, &word| (value << 32) + i128::from(word));
    let n = unpack(value.numerator().magnitude().limbs());
    (if matches!(value.numerator().sign(), IntegerSign::Negative) { -n } else { n }, unpack(value.denominator().limbs()))
}

fn separate(left: &QuadraticRef<'_, '_, '_>, right: &QuadraticRef<'_, '_, '_>, h: u64, precision: Option<u64>) -> (i128, i128) {
    let cap = rational_separator_capacity(h, precision).unwrap();
    let mut work = vec![0x12345678; cap.workspace_layout().capacity()];
    let mut n = vec![0; cap.output_capacity().limb_capacity()];
    let mut d = n.clone();
    let result = strict_rational_separator(left, right, RationalSlot { numerator: &mut n, denominator: &mut d }, &mut work, &cap, TOKEN).unwrap();
    work.fill(0);
    value(&result)
}

#[test]
fn rational_and_mixed_brackets_have_independent_integer_witnesses() {
    let mut half = Input::small(1, 2);
    let mut negative = Input::small(-3, 5);
    let mut zero = Input::small(0, 1);
    let mut third = Input::small(1, 3);
    let (half, negative, zero, third) = (half.view(), negative.view(), zero.view(), third.view());
    let (n, d) = separate(&QuadraticRef::rational(&negative), &QuadraticRef::rational(&half), 3, Some(0));
    assert!(n * 5 > -3 * d && 2 * n < d);
    let (n, d) = separate(&QuadraticRef::rational(&half), &radical(&zero, &third, QuadraticBranch::Positive), 3, Some(8));
    assert!(2 * n > d && 3 * n * n < d * d);
    let (n, d) = separate(&radical(&zero, &third, QuadraticBranch::Negative), &radical(&zero, &third, QuadraticBranch::Positive), 3, Some(0));
    assert_eq!((n, d), (0, 1));
}

#[test]
fn close_roots_of_different_domains_keep_open_bounds_in_both_branches() {
    let scale = 1_i128 << 24;
    let mut zero = Input::small(0, 1);
    let mut near = Input::small((2 * scale + 1) as i32, scale as u32);
    let mut two = Input::small(2, 1);
    let (zero, near, two) = (zero.view(), near.view(), two.view());
    for (branch, positive) in [(QuadraticBranch::Positive, true), (QuadraticBranch::Negative, false)] {
        let n1 = radical(&zero, &two, branch);
        let n2 = radical(&zero, &near, branch);
        let (left, right) = if positive { (&n1, &n2) } else { (&n2, &n1) };
        let (n, d) = separate(left, right, 26, None);
        assert_eq!(n > 0, positive);
        assert!(2 * d * d < n * n && scale * n * n < (2 * scale + 1) * d * d);
    }
}

#[test]
fn exact_equality_cancellation_and_insufficient_capacity_are_distinct() {
    let mut zero = Input::small(0, 1);
    let mut one = Input::small(1, 1);
    let mut two = Input::small(2, 1);
    let (zero, one, two) = (zero.view(), one.view(), two.view());
    let a = QuadraticRef::rational(&one);
    let b = radical(&zero, &two, QuadraticBranch::Positive);
    let cap = rational_separator_capacity(2, Some(0)).unwrap();
    let mut workspace = vec![17; cap.workspace_layout().capacity()];
    let keep = workspace.clone();
    let word_count = cap.output_capacity().limb_capacity();
    let mut n = vec![44; word_count];
    let mut d = vec![55; word_count];
    let state = CancellationState::new();
    state.request_cancel();
    let last = workspace.len() - 1;
    for (left, right, words, token, error) in [
        (&b, &a, 0, state.token(), ErrorCode::Cancelled),
        (&a, &b, last, TOKEN, ErrorCode::RepresentationCapacityExceeded),
        (&a, &a, last + 1, TOKEN, ErrorCode::ContractMismatch),
        (&b, &a, last + 1, TOKEN, ErrorCode::ContractMismatch),
        (&a, &b, last + 1, TOKEN, ErrorCode::RepresentationCapacityExceeded),
    ] {
        let result = strict_rational_separator(left, right, RationalSlot { numerator: &mut n, denominator: &mut d },
            &mut workspace[..words], &cap, token);
        assert_eq!(result.err().unwrap().code, error);
        assert!(n.iter().all(|&word| word == 44));
        assert!(d.iter().all(|&word| word == 55));
        if words <= last { assert_eq!(workspace, keep); }
    }
}
