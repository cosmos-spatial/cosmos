//! 闭盒端点整数包络在精确相等、近等与失败边界处的行为。
#[allow(dead_code)]
mod quadratic_comparison_support;
#[allow(dead_code)]
mod rational_operations_support;

use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_numeric::{IntegerSign, QuadraticBranch, RadicalRef, RationalRef, compare_bound_radical,
    quadratic_comparison_capacity};
use core::cmp::Ordering::{Equal, Greater};
use quadratic_comparison_support::Storage;
use rational_operations_support::Input;

#[test]
fn bound_order_preserves_exact_results_and_preflight() {
    use QuadraticBranch::{Negative as NegativeRoot, Positive as PositiveRoot};
    let cancel = CancellationToken::empty();
    let mut data = [Input::small(0, 1), Input::small(1, 1), Input::small(1, 2),
        Input::small(-1, 1), Input::small(4, 1), Input::small(9, 4), Input::small(100, 1)];
    let [zero, one, half, minus_one, four, nine_quarters, hundred] = data.each_mut().map(Input::view);
    let root = |center, branch, radicand| RadicalRef::new(center, branch, radicand).unwrap();
    let left = root(&minus_one, PositiveRoot, &hundred);
    let right = root(&zero, PositiveRoot, &four);

    // 1+√(n²+1) 严格大于 √((n+1)²+1)：平方差为 2(√(n²+1)−n)。
    // n=2^60 的区间相交，n=2^64 的两个根内分子超出四字。
    let mut wide = [Input::new(&[1, 0, 0, 1 << 24], IntegerSign::Positive, &[1]),
        Input::new(&[2, 1 << 29, 0, 1 << 24], IntegerSign::Positive, &[1]),
        Input::new(&[1, 0, 0, 0, 1], IntegerSign::Positive, &[1]),
        Input::new(&[2, 0, 2, 0, 1], IntegerSign::Positive, &[1])];
    let [near, next, too_wide, next_too_wide] = wide.each_mut().map(Input::view);
    let large = cosmos_numeric::create_rational_from_i128(i128::MAX - 1, 1).unwrap();
    let large: RationalRef<'_, '_> = large.as_ref(cancel).unwrap();
    let capacity = quadratic_comparison_capacity(129).unwrap();
    let mut storage = Storage::new(&capacity);
    let before = storage.snapshot();
    assert_eq!(compare_bound_radical(left, right, storage.parts(), &capacity, cancel).unwrap(), Greater);
    assert_eq!(storage.snapshot(), before);

    for (a, b, expected) in [
        // −√(9/4) = 1/2−√4，两种根式表示由同一个精确比较合同裁决。
        (root(&zero, NegativeRoot, &nine_quarters), root(&half, NegativeRoot, &four), Equal),
        (root(&one, PositiveRoot, &near), root(&zero, PositiveRoot, &next), Greater),
        (root(&one, PositiveRoot, &too_wide), root(&zero, PositiveRoot, &next_too_wide), Greater),
        // 单个中心可表示，尝试加上正根包络的上界会溢出 i128。
        (root(&large, PositiveRoot, &four), root(&zero, PositiveRoot, &four), Greater),
    ] {
        assert_eq!(compare_bound_radical(a, b, storage.parts(), &capacity, cancel).unwrap(), expected);
        assert_eq!(compare_bound_radical(b, a, storage.parts(), &capacity, cancel).unwrap(), expected.reverse());
    }

    let undersized = quadratic_comparison_capacity(6).unwrap();
    assert_eq!(compare_bound_radical(left, right, storage.parts(), &undersized, cancel).unwrap_err().code,
        ErrorCode::InternalInvariantViolation);
    storage.work[7].pop();
    let before = storage.snapshot();
    let cancelled = CancellationState::new();
    cancelled.request_cancel();
    assert_eq!(compare_bound_radical(left, right, storage.parts(), &undersized, cancelled.token()).unwrap_err().code,
        ErrorCode::Cancelled);
    assert_eq!(compare_bound_radical(left, right, storage.parts(), &capacity, cancel).unwrap_err().code,
        ErrorCode::InternalInvariantViolation);
    assert_eq!(storage.snapshot(), before);
}
