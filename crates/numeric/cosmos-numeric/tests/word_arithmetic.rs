use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, Result};
use cosmos_numeric::{
    IntegerSign::{Negative, Positive, Zero}, RationalRef, add_rational, div_rational, mul_rational,
    rational_arithmetic_capacity, sub_rational,
};

#[allow(dead_code)]
mod rational_operations_support;
use rational_operations_support::{Input, Storage, assert_parts};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn unsigned_128_bit_boundary_and_opposite_sign_keep_exact_parts_and_tails() {
    let mut a = Input::new(&[u32::MAX - 1, u32::MAX], Positive, &[u32::MAX; 2]);
    let mut b = Input::new(&[u32::MAX - 1, 0x7fff_ffff], Positive, &[u32::MAX, 0x7fff_ffff]);
    let (a, b) = (a.view(), b.view());
    let cap = rational_arithmetic_capacity(&a, &b).unwrap();
    assert_eq!(cap.result_capacity().max_bits(), 128);
    let mut out = Storage::new(&cap);
    out.n.extend([0xfeed; 2]);
    out.d.extend([0xfeed; 2]);
    let initial_work = out.work.clone();
    let sum = out.binary(add_rational, &a, &b, &cap, TOKEN).unwrap();
    // 左右分别为 1−1/(2^64−1) 和 1−1/(2^63−1)。两分母互素。
    assert_parts(&sum, &[4, 0x8000_0000, 0xffff_fffb, u32::MAX], Positive,
        &[1, 0x8000_0000, 0xffff_fffe, 0x7fff_ffff]);
    assert_eq!(&out.n[4..], &[0xfeed; 2]);
    assert_eq!(&out.d[4..], &[0xfeed; 2]);
    let sum_words = out.n.clone();
    let difference = out.binary(sub_rational, &b, &a, &cap, TOKEN).unwrap();
    assert_parts(&difference, &[0, 0x8000_0000], Negative,
        &[1, 0x8000_0000, 0xffff_fffe, 0x7fff_ffff]);
    assert_eq!(&out.n[2..], &sum_words[2..]);
    assert_eq!(out.work, initial_work);
}

#[test]
fn exact_division_negative_product_and_cancellation_to_zero_keep_canonical_outputs() {
    let mut a = Input::small(-4, 3);
    let mut b = Input::small(-10, 9);
    let mut c = Input::small(4, 3);
    let (a, b, c) = (a.view(), b.view(), c.view());
    let cap = rational_arithmetic_capacity(&a, &b).unwrap();
    let mut out = Storage::new(&cap);
    let initial = out.work.clone();
    assert_parts(&out.binary(div_rational, &a, &b, &cap, TOKEN).unwrap(), &[6], Positive, &[5]);
    assert_parts(&out.binary(mul_rational, &b, &c, &cap, TOKEN).unwrap(), &[40], Negative, &[27]);
    let before_cancel_to_zero = out.n.clone();
    assert_parts(&out.binary(add_rational, &a, &c, &cap, TOKEN).unwrap(), &[], Zero, &[1]);
    assert_eq!(out.n, before_cancel_to_zero);
    assert_eq!(out.work, initial);
}

#[test]
fn the_129_bit_plan_keeps_the_wide_path() {
    let mut a = Input::new(&[u32::MAX; 2], Positive, &[u32::MAX - 1, u32::MAX]);
    let mut b = Input::new(&[u32::MAX - 2, u32::MAX], Positive, &[u32::MAX - 3, u32::MAX]);
    let (a, b) = (a.view(), b.view());
    let cap = rational_arithmetic_capacity(&a, &b).unwrap();
    assert_eq!(cap.result_capacity().max_bits(), 129);
    let mut out = Storage::new(&cap);
    let initial = out.work.clone();
    assert_parts(&out.binary(add_rational, &a, &b, &cap, TOKEN).unwrap(),
        &[5, 0, 0xffff_fffb, u32::MAX], Positive, &[4, 0, 0xffff_fffd, 0x7fff_ffff]);
    assert_ne!(out.work, initial);
}

#[test]
fn narrow_permit_short_last_slot_and_cancel_preserve_preflight_contract() {
    let mut a = Input::small(-11, 13);
    let mut b = Input::small(5, 3);
    let mut unit = Input::small(1, 1);
    let mut zero = Input::small(0, 1);
    let (a, b, unit, zero) = (a.view(), b.view(), unit.view(), zero.view());
    let cap = rational_arithmetic_capacity(&a, &b).unwrap();
    let too_narrow = rational_arithmetic_capacity(&unit, &unit).unwrap();
    assert_eq!(cap.result_capacity().limb_capacity(), too_narrow.result_capacity().limb_capacity());
    let mut out = Storage::new(&cap);
    let before = out.snapshot();
    let state = CancellationState::new();
    state.request_cancel();
    let check = |result: Result<RationalRef<'_, '_>>, code| {
        let error = result.err().unwrap();
        assert_eq!((error.code, error.stage, error.input_index), (code, None, None));
    };
    check(out.binary(div_rational, &a, &zero, &cap, state.token()), ErrorCode::Cancelled);
    check(out.binary(div_rational, &a, &zero, &cap, TOKEN), ErrorCode::InternalInvariantViolation);
    check(out.binary(add_rational, &a, &b, &too_narrow, TOKEN), ErrorCode::InternalInvariantViolation);
    let (n, d, mut work) = out.parts();
    work.r7 = &mut work.r7[..0];
    check(mul_rational(&a, &b, n, d, work, &cap, TOKEN), ErrorCode::InternalInvariantViolation);
    assert_eq!(out.snapshot(), before);
}
