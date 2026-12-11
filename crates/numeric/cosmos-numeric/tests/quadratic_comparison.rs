//! 以有理隔离区间及整数恒等式独立确定二次标量次序。
#[allow(dead_code)]
mod rational_operations_support;
mod quadratic_comparison_support;
use rational_operations_support::Input;
use quadratic_comparison_support::{Storage, irrational};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, Result};
use cosmos_numeric::*;
use core::cmp::Ordering;

fn assert_error<T>(result: Result<T>, code: ErrorCode) {
    match result {
        Err(error) => {
            assert_eq!(error.code, code);
            assert_eq!((error.stage, error.input_index), (None, None));
        }
        Ok(_) => panic!("错误不能伪装为符号、排序或受检标量"),
    }
}

#[test]
fn short_rational_order_at_two_word_product_limit() {
    fn words(n: u64) -> [u32; 2] { [n as u32, (n >> 32) as u32] }
    let m = u64::MAX;
    let make = |n, d, sign| Input::new(&words(n), sign, &words(d));
    use IntegerSign::{Negative, Positive};
    let mut inputs = [
        make(m - 1, m - 2, Negative),
        make(m, m - 1, Negative),
        Input::small(0, 1),
        make(m, m - 1, Positive),
        make(m - 1, m - 2, Positive),
        make(m - 1, m - 2, Positive),
    ];
    let values = inputs.each_mut().map(Input::view);
    let ordered = values.each_ref().map(QuadraticRef::rational);
    let capacity = quadratic_comparison_capacity(64).unwrap();
    let mut storage = Storage::new(&capacity);
    let cancel = CancellationToken::empty();
    for (i, left) in ordered.iter().enumerate() {
        for (j, right) in ordered.iter().enumerate() {
            // (m−1)²−m(m−2)=1，两个积均跨越 u64。负数反序，最后两项由独立存储得到同值。
            assert_eq!(storage.compare(left, right, &capacity, cancel).unwrap(), i.min(4).cmp(&j.min(4)));
        }
    }
    let short = quadratic_comparison_capacity(63).unwrap();
    assert_error(storage.compare(&ordered[0], &ordered[1], &short, cancel), ErrorCode::InternalInvariantViolation);
    storage.work[7].pop();
    assert_error(storage.compare(&ordered[0], &ordered[1], &capacity, cancel), ErrorCode::InternalInvariantViolation);
    let cancelled = CancellationState::new();
    cancelled.request_cancel();
    assert_error(storage.compare(&ordered[0], &ordered[1], &short, cancelled.token()), ErrorCode::Cancelled);
}

#[test]
fn root_component_order_preserves_opposed_sums_and_wide_values() {
    let mut inputs = [
        Input::small(0, 1), Input::small(1, 1), Input::small(3, 1), Input::small(4, 1),
        Input::small(5, 1), Input::small(9, 1),
        Input::new(&[1, 0, 1], IntegerSign::Positive, &[0, 0, 1]),
    ];
    let [zero, one, three, four, five, nine, wide] = inputs.each_mut().map(Input::view);
    let capacity = quadratic_comparison_capacity(65).unwrap();
    let mut storage = Storage::new(&capacity);
    let cancel = CancellationToken::empty();
    let positive = QuadraticBranch::Positive;
    let negative = QuadraticBranch::Negative;
    let three_squared = RadicalRef::new(&zero, positive, &nine).unwrap();
    for (radicand, order) in [(&three, Ordering::Less), (&four, Ordering::Equal), (&five, Ordering::Greater)] {
        // 1+√3<1+√4=√9<1+√5，中心差和根项差相反，仍必须精确裁决。
        let left = RadicalRef::new(&one, positive, radicand).unwrap();
        assert_eq!(compare_radical(left, three_squared, storage.parts(), &capacity, cancel).unwrap(), order);
        assert_eq!(compare_radical(three_squared, left, storage.parts(), &capacity, cancel).unwrap(), order.reverse());
    }
    let low = RadicalRef::new(&zero, negative, &five).unwrap();
    let root_only = RadicalRef::new(&zero, negative, &three).unwrap();
    let high = RadicalRef::new(&one, negative, &three).unwrap();
    assert_eq!(compare_radical(low, root_only, storage.parts(), &capacity, cancel).unwrap(), Ordering::Less);
    assert_eq!(compare_radical(low, high, storage.parts(), &capacity, cancel).unwrap(), Ordering::Less);
    let narrow = QuadraticRef::rational(&one);
    let wide_center = QuadraticRef::rational(&wide);
    let wide_root = RadicalRef::new(&zero, positive, &wide).unwrap();
    let unit_root = RadicalRef::new(&zero, positive, &one).unwrap();
    // 三字有理数为 1+2^-64。中心或根内数跨字时均不能截断高位。
    assert_eq!(storage.compare(&wide_center, &narrow, &capacity, cancel).unwrap(), Ordering::Greater);
    assert_eq!(compare_radical(wide_root, unit_root, storage.parts(), &capacity, cancel).unwrap(), Ordering::Greater);
}

#[test]
fn different_domains_nearby_beyond_i128_and_negative_gamma() {
    let mut zero = Input::small(0, 1);
    let mut one = Input::small(1, 1);
    let mut minus_one = Input::small(-1, 1);
    // n=2^64，b=n²+1，d=(n+1)²+1；两根内数均严格在相邻平方之间。
    let mut b = Input::new(&[1, 0, 0, 0, 1], IntegerSign::Positive, &[1]);
    let mut d = Input::new(&[2, 0, 2, 0, 1], IntegerSign::Positive, &[1]);
    let (zero, one, minus_one, b, d) = (zero.view(), one.view(), minus_one.view(), b.view(), d.view());
    let capacity = quadratic_comparison_capacity(129).unwrap();
    let mut storage = Storage::new(&capacity);
    // (1+√b)²−d=2(√b−n)>0；b*d=(n²+n+1)²+1，严格非平方，确属异域。
    for (a, branch, expected) in [(&one, QuadraticBranch::Positive, Ordering::Greater),
        (&minus_one, QuadraticBranch::Negative, Ordering::Less)] {
        let left = irrational(a, &b, branch);
        let right = irrational(&zero, &d, branch);
        assert_eq!(storage.compare(&left, &right, &capacity, CancellationToken::empty()).unwrap(), expected);
        assert_eq!(storage.compare(&right, &left, &capacity, CancellationToken::empty()).unwrap(), expected.reverse());
        assert_eq!(storage.compare(&left, &left, &capacity, CancellationToken::empty()).unwrap(), Ordering::Equal);
    }
}

#[test]
fn fractional_components_order_roots_and_second_radical_with_negative_images() {
    let (mut zero, mut third, mut half, mut two_thirds) =
        (Input::small(0, 1), Input::small(1, 3), Input::small(1, 2), Input::small(2, 3));
    let (mut minus_half, mut minus_third) = (Input::small(-1, 2), Input::small(-1, 3));
    let (zero, third, half, two_thirds, minus_half, minus_third) =
        (zero.view(), third.view(), half.view(), two_thirds.view(), minus_half.view(), minus_third.view());
    let capacity = quadratic_comparison_capacity(2).unwrap();
    let mut storage = Storage::new(&capacity);
    let roots = [irrational(&zero, &third, QuadraticBranch::Positive),
        irrational(&zero, &half, QuadraticBranch::Positive),
        irrational(&zero, &two_thirds, QuadraticBranch::Positive)];
    // 正数开根严格保序：1/3<1/2<2/3，独立按正分母交叉乘积核实。
    assert!(2 < 3 && 3 < 4);
    for pair in roots.windows(2) {
        assert_eq!(compare_quadratic(&pair[0], &pair[1], storage.parts(), &capacity,
            CancellationToken::empty()).unwrap(), Ordering::Less);
        assert_eq!(compare_quadratic(&pair[1], &pair[0], storage.parts(), &capacity,
            CancellationToken::empty()).unwrap(), Ordering::Greater);
    }
    // α=1/2+√(1/3)<11/10<17/15<β=1/3+√(2/3)：
    // √(1/3)<3/5 由 25<27，11/10<17/15 由 33<34，√(2/3)>4/5 由 48<50。
    assert!(5*5 < 3*3*3);
    assert!(11*15 < 17*10);
    assert!(3*4*4 < 2*5*5);
    for (a, c, branch, expected) in [(&half, &third, QuadraticBranch::Positive, Ordering::Less),
        (&minus_half, &minus_third, QuadraticBranch::Negative, Ordering::Greater)] {
        let alpha = irrational(a, &third, branch);
        let beta = irrational(c, &two_thirds, branch);
        // 正像的 p=1/6、v=−11/36、w=1/3，第二次 S 两项异号；负像核负 gamma 反序。
        assert_eq!(compare_quadratic(&alpha, &beta, storage.parts(), &capacity,
            CancellationToken::empty()).unwrap(), expected);
        assert_eq!(compare_quadratic(&beta, &alpha, storage.parts(), &capacity,
            CancellationToken::empty()).unwrap(), expected.reverse());
    }
}

#[test]
fn rational_isolation_intervals_order_all_mixed_pairs_and_exact_equal_views() {
    // 141/100<√2<142/100，244/100<√6<245/100；平方整数端点独立核实。
    assert!(141*141 < 2*10000 && 2*10000 < 142*142);
    assert!(244*244 < 6*10000 && 6*10000 < 245*245);
    let cases = [(-3, 0, false, -300, -300), (-1, 2, false, -242, -241),
        (0, 2, false, -142, -141), (1, 2, false, -42, -41), (0, 0, false, 0, 0),
        (1, 0, false, 100, 100), (0, 2, true, 141, 142),
        (1, 2, true, 241, 242), (0, 6, true, 244, 245), (3, 0, false, 300, 300)];
    for pair in cases.windows(2) { assert!(pair[0].4 < pair[1].3); }
    let capacity = quadratic_comparison_capacity(3).unwrap();
    let mut storage = Storage::new(&capacity);
    for (i, &(a, b, plus, _, _)) in cases.iter().enumerate() {
        for (j, &(c, d, plus_right, _, _)) in cases.iter().enumerate() {
            let (mut a, mut b, mut c, mut d) = (Input::small(a, 1), Input::small(b, 1), Input::small(c, 1), Input::small(d, 1));
            let (a, b, c, d) = (a.view(), b.view(), c.view(), d.view());
            let left = if b.numerator().magnitude().limbs().is_empty() { QuadraticRef::rational(&a) }
                else { irrational(&a, &b, if plus { QuadraticBranch::Positive } else { QuadraticBranch::Negative }) };
            let right = if d.numerator().magnitude().limbs().is_empty() { QuadraticRef::rational(&c) }
                else { irrational(&c, &d, if plus_right { QuadraticBranch::Positive } else { QuadraticBranch::Negative }) };
            // 对角项由不同 backing 的受检借用形成，不能只靠指针自等返回相等。
            assert_eq!(storage.compare(&left, &right, &capacity, CancellationToken::empty()).unwrap(), i.cmp(&j));
        }
    }
}

#[test]
fn single_radical_covers_zero_same_sign_opposite_sign_and_square_degeneracy() {
    use IntegerSign::{Negative as N, Zero as Z, Positive as P};
    use Ordering::{Less as L, Equal as E, Greater as G};
    let capacity = quadratic_comparison_capacity(3).unwrap();
    let mut storage = Storage::new(&capacity);
    for (p, epsilon, r, expected) in [(-2, P, 0, L), (1, Z, 2, G), (0, N, 2, L),
        (1, P, 2, G), (-1, N, 2, L), (2, N, 2, G), (1, N, 2, L),
        (-2, P, 2, L), (-1, P, 2, G), (2, N, 4, E), (-2, P, 4, E), (0, P, 0, E)] {
        let (mut p, mut r) = (Input::small(p, 1), Input::small(r, 1));
        let (p, r) = (p.view(), r.view());
        assert_eq!(sign_single_radical(&p, epsilon, &r, storage.parts(), &capacity, CancellationToken::empty()).unwrap(), expected);
    }
    let (mut p, mut r) = (Input::small(3, 2), Input::small(9, 4));
    let (p, r) = (p.view(), r.view());
    let capacity = quadratic_comparison_capacity(4).unwrap();
    let mut storage = Storage::new(&capacity);
    assert_eq!(sign_single_radical(&p, N, &r, storage.parts(), &capacity, CancellationToken::empty()).unwrap(), E);
}

#[test]
fn comparison_only_radicals_allow_square_and_rational_equality() {
    let mut values = [Input::small(0, 1), Input::small(1, 2), Input::small(9, 4),
        Input::small(4, 1), Input::small(2, 1), Input::small(-3, 2), Input::small(-1, 1)];
    let [zero, half, nine_quarters, four, two, minus_three_halves, minus_one] =
        values.each_mut().map(Input::view);
    let a = RadicalRef::new(&zero, QuadraticBranch::Negative, &nine_quarters).unwrap();
    let b = RadicalRef::new(&half, QuadraticBranch::Negative, &four).unwrap();
    let rational = QuadraticRef::rational(&minus_three_halves);
    let negative_root_two = irrational(&zero, &two, QuadraticBranch::Negative);
    let capacity = quadratic_comparison_capacity(4).unwrap();
    let mut storage = Storage::new(&capacity);
    let cancel = CancellationToken::empty();
    // −√(9/4) = 1/2−√4 = −3/2 < −√2，最后一个不等式由 9/4>2 决定。
    for (left, right, expected) in [(a, b, Ordering::Equal), (a, (&rational).into(), Ordering::Equal),
        (b, (&negative_root_two).into(), Ordering::Less)] {
        assert_eq!(compare_radical(left, right, storage.parts(), &capacity, cancel).unwrap(), expected);
        assert_eq!(compare_radical(right, left, storage.parts(), &capacity, cancel).unwrap(), expected.reverse());
    }
    for bad in [&zero, &minus_one] {
        assert_error(RadicalRef::new(&half, QuadraticBranch::Positive, bad), ErrorCode::InternalInvariantViolation);
    }
}

#[test]
fn checked_input_rejects_square_zero_negative_and_keeps_only_borrowed_components() {
    let mut a = Input::small(1, 1);
    let a = a.view();
    let cancelled = CancellationState::new();
    cancelled.request_cancel();
    for (n, d, valid) in [(0, 1, false), (-2, 1, false), (4, 1, false), (9, 16, false),
        (1, 1, false), (9, 2, true), (1, 2, true)] {
        let mut b = Input::small(n, d);
        let b = b.view();
        let (sc, rc, tc) = rational_square_capacity(&b).unwrap();
        let (mut s, mut r, mut t) = (vec![91; sc.limb_capacity()], vec![92; rc.limb_capacity()], vec![93; tc.limb_capacity()]);
        let before = (s.clone(), r.clone(), t.clone());
        assert_error(QuadraticRef::irrational(&a, QuadraticBranch::Negative, &b, &mut s, &mut r, &mut t,
            &sc, &rc, &tc, cancelled.token()), ErrorCode::Cancelled);
        assert_eq!((s.clone(), r.clone(), t.clone()), before);
        let result = QuadraticRef::irrational(&a, QuadraticBranch::Positive, &b, &mut s, &mut r, &mut t,
            &sc, &rc, &tc, CancellationToken::empty());
        if valid {
            let value = result.unwrap();
            drop((s, r, t));
            let capacity = quadratic_comparison_capacity(4).unwrap();
            let mut storage = Storage::new(&capacity);
            assert_eq!(storage.compare(&value, &QuadraticRef::rational(&a), &capacity, CancellationToken::empty()).unwrap(), Ordering::Greater);
        } else { assert_error(result, ErrorCode::InternalInvariantViolation); }
    }
}

#[test]
fn comparison_and_sign_preflight_all_slots_cancellation_bit_permission_and_reuse() {
    let (mut a, mut b, mut c, mut d) = (Input::small(1, 1), Input::small(2, 1), Input::small(0, 1), Input::small(6, 1));
    let (a, b, c, d) = (a.view(), b.view(), c.view(), d.view());
    let (left, right) = (irrational(&a, &b, QuadraticBranch::Positive), irrational(&c, &d, QuadraticBranch::Positive));
    let capacity = quadratic_comparison_capacity(3).unwrap();
    assert_eq!(capacity.comparison_capacity().max_bits(), 66);
    assert_eq!(capacity.workspace_capacity().max_bits(), 135);
    assert_eq!(capacity.amplitude_layout().capacity(), 94);
    let cancelled = CancellationState::new();
    cancelled.request_cancel();
    for short in 0..26 {
        let mut storage = Storage::new(&capacity);
        if short < 18 { storage.comparisons[short/2][short%2].pop(); }
        else { storage.work[short-18].pop(); }
        let before = storage.snapshot();
        assert_error(storage.compare(&left, &right, &capacity, cancelled.token()), ErrorCode::Cancelled);
        assert_error(storage.compare(&left, &right, &capacity, CancellationToken::empty()), ErrorCode::InternalInvariantViolation);
        assert_error(sign_single_radical(&a, IntegerSign::Positive, &b, storage.parts(), &capacity, cancelled.token()), ErrorCode::Cancelled);
        assert_error(sign_single_radical(&a, IntegerSign::Positive, &b, storage.parts(), &capacity, CancellationToken::empty()), ErrorCode::InternalInvariantViolation);
        assert_eq!(storage.snapshot(), before);
    }
    // 位许可与机器字数分开：L=3/4 的 M 落在同样字数，工作片另按较大许可预备。
    // 输入 b=8 仍不能借尾部或额外初始化空间越权。
    let mut larger = Input::small(8, 1);
    let larger = larger.view();
    let large_left = irrational(&a, &larger, QuadraticBranch::Positive);
    let small_capacity = quadratic_comparison_capacity(3).unwrap();
    let actual_capacity = quadratic_comparison_capacity(4).unwrap();
    assert_eq!(small_capacity.comparison_capacity().limb_capacity(), actual_capacity.comparison_capacity().limb_capacity());
    let mut storage = Storage::new(&actual_capacity);
    let before = storage.snapshot();
    assert_error(storage.compare(&large_left, &QuadraticRef::rational(&c), &small_capacity, CancellationToken::empty()), ErrorCode::InternalInvariantViolation);
    assert_error(sign_single_radical(&a, IntegerSign::Positive, &larger, storage.parts(), &small_capacity, CancellationToken::empty()), ErrorCode::InternalInvariantViolation);
    assert_eq!(storage.snapshot(), before);
    let mut storage = Storage::new(&capacity);
    let before = storage.snapshot();
    assert_error(storage.compare(&left, &right, &capacity, cancelled.token()), ErrorCode::Cancelled);
    assert_eq!(storage.snapshot(), before);
    assert_eq!(storage.compare(&left, &right, &capacity, CancellationToken::empty()).unwrap(), Ordering::Less);
    assert_eq!(storage.compare(&right, &left, &capacity, CancellationToken::empty()).unwrap(), Ordering::Greater);
    let mut negative = Input::small(-2, 1);
    let negative = negative.view();
    let before = storage.snapshot();
    assert_error(sign_single_radical(&a, IntegerSign::Zero, &negative, storage.parts(), &capacity, CancellationToken::empty()), ErrorCode::InternalInvariantViolation);
    assert_eq!(storage.snapshot(), before);
    assert_error(quadratic_comparison_capacity(0), ErrorCode::InternalInvariantViolation);
    assert_error(quadratic_comparison_capacity(u64::MAX), ErrorCode::RepresentationCapacityExceeded);
}
