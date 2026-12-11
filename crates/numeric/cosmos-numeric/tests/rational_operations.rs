//! 以独立整数等式和字面多字结果核对借用式有理运算。
mod rational_operations_support;
use rational_operations_support::*;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, Result};
use cosmos_numeric::*;

#[test]
fn opposite_sign_cross_products_return_reduced_difference() {
    let mut a = Input::small(-1, 2);
    let mut b = Input::small(1, 3);
    let left = a.view();
    let right = b.view();
    let capacity = rational_arithmetic_capacity(&left, &right).unwrap();
    let mut storage = Storage::new(&capacity);
    let result = storage.binary(add_rational, &left, &right, &capacity, CancellationToken::empty()).unwrap();
    assert_parts(&result, &[1], IntegerSign::Negative, &[6]);
}

fn assert_error<T>(result: Result<T>, code: ErrorCode) {
    match result {
        Err(error) => {
            assert_eq!(error.code, code);
            assert_eq!((error.stage, error.input_index), (None, None));
        }
        Ok(_) => panic!("必须拒绝且不交付数学值"),
    }
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 { (a, b) = (b, a % b); }
    a
}

fn assert_small(value: &RationalRef<'_, '_>, mut n: i64, mut d: i64) {
    if d < 0 { n = -n; d = -d; }
    let g = gcd(n.abs(), d);
    n /= g;
    d /= g;
    let sign = if n == 0 { IntegerSign::Zero } else if n < 0 { IntegerSign::Negative } else { IntegerSign::Positive };
    let magnitude = [n.unsigned_abs() as u32];
    assert_parts(value, if n == 0 { &[] } else { &magnitude }, sign, &[d as u32]);
}

#[test]
fn four_operations_match_independent_small_integer_equations() {
    // 有界独立 i64 参考覆盖两种异号幅值顺序、零、相消与跨因子约分。
    let cases = [(-1, 2, 1, 3), (1, 3, -1, 2), (-2, 3, -3, 4),
        (2, 3, 3, 4), (0, 7, -2, 5), (-3, 7, 0, 9), (5, 6, 5, 6),
        (-5, 6, 5, 6), (2, 9, 3, 4)];
    for (a, b, c, d) in cases {
        let mut ai = Input::small(a, b);
        let mut bi = Input::small(c, d);
        let left = ai.view();
        let right = bi.view();
        let capacity = rational_arithmetic_capacity(&left, &right).unwrap();
        let mut storage = Storage::new(&capacity);
        let (a, b, c, d) = (a as i64, b as i64, c as i64, d as i64);
        for (op, n, den) in [
            (add_rational as Binary, a*d+c*b, b*d),
            (sub_rational as Binary, a*d-c*b, b*d),
            (mul_rational as Binary, a*c, b*d),
        ] {
            let value = storage.binary(op, &left, &right, &capacity, CancellationToken::empty()).unwrap();
            assert_small(&value, n, den);
        }
        if c != 0 {
            let value = storage.binary(div_rational, &left, &right, &capacity, CancellationToken::empty()).unwrap();
            assert_small(&value, a*d, b*c);
        }
    }
}

#[test]
fn multiword_arithmetic_and_shared_input_square_exceed_i128() {
    let big = [0, 0, 0, 0, 0, 1]; // 2^160，不能经由 i128 计算。
    let mut ai = Input::new(&big, IntegerSign::Positive, &[3]);
    let mut bi = Input::small(1, 3);
    let left = ai.view();
    let right = bi.view();
    let capacity = rational_arithmetic_capacity(&left, &left).unwrap();
    let mut storage = Storage::new(&capacity);
    let plus = storage.binary(add_rational, &left, &right, &capacity, CancellationToken::empty()).unwrap();
    assert_parts(&plus, &[1, 0, 0, 0, 0, 1], IntegerSign::Positive, &[3]);
    let minus = storage.binary(sub_rational, &left, &right, &capacity, CancellationToken::empty()).unwrap();
    assert_parts(&minus, &[0x55555555; 5], IntegerSign::Positive, &[1]);
    let product = storage.binary(mul_rational, &left, &right, &capacity, CancellationToken::empty()).unwrap();
    assert_parts(&product, &big, IntegerSign::Positive, &[9]);
    let quotient = storage.binary(div_rational, &left, &right, &capacity, CancellationToken::empty()).unwrap();
    assert_parts(&quotient, &big, IntegerSign::Positive, &[1]);
    let square = storage.binary(mul_rational, &left, &left, &capacity, CancellationToken::empty()).unwrap();
    assert_parts(&square, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1], IntegerSign::Positive, &[9]);
    assert_parts(&left, &big, IntegerSign::Positive, &[3]);
    assert_parts(&right, &[1], IntegerSign::Positive, &[3]);
}

#[test]
fn square_root_keeps_exact_root_and_distinguishes_both_remainders() {
    for (n, d, expected) in [(9, 16, Some((3, 4))), (0, 17, Some((0, 1))),
        (-9, 16, None), (9, 2, None), (2, 9, None), (1, 2, None), (1, 1, Some((1, 1)))] {
        let mut input = Input::small(n, d);
        let view = input.view();
        let capacity = rational_sqrt_capacity(&view).unwrap();
        let mut storage = Storage::new(&capacity);
        let result = storage.root(&view, &capacity, CancellationToken::empty()).unwrap();
        match (result, expected) {
            (Some(root), Some((n, d))) => assert_small(&root, n, d),
            (None, None) => (),
            _ => panic!("平方分类或根值不符"),
        }
    }
    // (2^160+1)^2 = 2^320+2^161+1；根本身也超过 128 位。
    let square = [1, 0, 0, 0, 0, 2, 0, 0, 0, 0, 1];
    let mut input = Input::new(&square, IntegerSign::Positive, &[9]);
    let view = input.view();
    let capacity = rational_sqrt_capacity(&view).unwrap();
    let mut storage = Storage::new(&capacity);
    let root = storage.root(&view, &capacity, CancellationToken::empty()).unwrap().unwrap();
    assert_parts(&root, &[1, 0, 0, 0, 0, 1], IntegerSign::Positive, &[3]);
    assert_parts(&view, &square, IntegerSign::Positive, &[9]);
    let mut non_square = Input::small(9, 2);
    let non_square = non_square.view();
    assert!(storage.root(&non_square, &capacity, CancellationToken::empty()).unwrap().is_none());
    let again = storage.root(&view, &capacity, CancellationToken::empty()).unwrap().unwrap();
    assert_parts(&again, &[1, 0, 0, 0, 0, 1], IntegerSign::Positive, &[3]);
}

#[test]
fn capacity_cancel_and_zero_divisor_refuse_before_writes_then_reuse() {
    let mut ai = Input::small(-5, 6);
    let mut bi = Input::small(3, 4);
    let mut zi = Input::small(0, 1);
    let left = ai.view();
    let right = bi.view();
    let zero = zi.view();
    let capacity = rational_arithmetic_capacity(&left, &right).unwrap();
    assert_eq!(capacity.result_capacity().max_bits(), 7);
    assert_eq!(capacity.workspace_capacity().max_bits(), 8);
    for short in 0..10 {
        let mut storage = Storage::new(&capacity);
        if short == 0 { storage.n.pop(); }
        else if short == 1 { storage.d.pop(); }
        else { storage.work[short-2].pop(); }
        let before = storage.snapshot();
        assert_error(storage.binary(add_rational, &left, &right, &capacity, CancellationToken::empty()), ErrorCode::InternalInvariantViolation);
        assert_eq!(storage.snapshot(), before);
    }
    let mut storage = Storage::new(&capacity);
    let before = storage.snapshot();
    let cancel = CancellationState::new();
    cancel.request_cancel();
    for op in [add_rational as Binary, sub_rational as Binary, mul_rational as Binary, div_rational as Binary] {
        assert_error(storage.binary(op, &left, &right, &capacity, cancel.token()), ErrorCode::Cancelled);
        assert_eq!(storage.snapshot(), before);
    }
    assert_error(storage.binary(div_rational, &zero, &zero, &capacity, cancel.token()), ErrorCode::Cancelled);
    assert_error(storage.binary(div_rational, &zero, &zero, &capacity, CancellationToken::empty()), ErrorCode::InternalInvariantViolation);
    assert_eq!(storage.snapshot(), before);
    let value = storage.binary(div_rational, &left, &right, &capacity, CancellationToken::empty()).unwrap();
    assert_small(&value, -10, 9);
}

#[test]
fn root_preflight_is_complete_for_negative_input_and_cancellation_has_priority() {
    let mut input = Input::small(-9, 16);
    let view = input.view();
    let capacity = rational_sqrt_capacity(&view).unwrap();
    assert_eq!(capacity.result_capacity().max_bits(), 3);
    assert_eq!(capacity.workspace_capacity().max_bits(), 5);
    let cancel = CancellationState::new();
    cancel.request_cancel();
    for short in 0..10 {
        let mut storage = Storage::new(&capacity);
        if short == 0 { storage.n.pop(); }
        else if short == 1 { storage.d.pop(); }
        else { storage.work[short-2].pop(); }
        let before = storage.snapshot();
        assert_error(storage.root(&view, &capacity, cancel.token()), ErrorCode::Cancelled);
        assert_error(storage.root(&view, &capacity, CancellationToken::empty()), ErrorCode::InternalInvariantViolation);
        assert_eq!(storage.snapshot(), before);
    }
}

#[test]
fn bit_permission_is_checked_separately_and_live_result_does_not_borrow_workspace() {
    let mut large = Input::new(&[0, 1], IntegerSign::Positive, &[1]);
    let mut small = Input::small(1, 1);
    let left = large.view();
    let right = small.view();
    let short = rational_arithmetic_capacity(&right, &right).unwrap();
    let mut storage = Storage::new(&short);
    // 实际字数足够仍不能借取整尾部绕过数学位许可。
    storage.n.resize(8, 91);
    storage.d.resize(8, 92);
    for slot in &mut storage.work { slot.resize(8, 93); }
    let before = storage.snapshot();
    assert_error(storage.binary(mul_rational, &left, &right, &short, CancellationToken::empty()), ErrorCode::InternalInvariantViolation);
    assert_eq!(storage.snapshot(), before);

    let capacity = rational_arithmetic_capacity(&left, &right).unwrap();
    let mut output_n = std::vec![0; capacity.result_capacity().limb_capacity()];
    let mut output_d = output_n.clone();
    let value = {
        let mut temporary = Storage::new(&capacity);
        let (_, _, workspace) = temporary.parts();
        add_rational(&left, &right, &mut output_n, &mut output_d, workspace, &capacity, CancellationToken::empty()).unwrap()
    };
    // 临时工作存储已真实释放；输出仍能独立读取。
    assert_parts(&value, &[1, 1], IntegerSign::Positive, &[1]);
}
