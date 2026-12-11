//! 真整除、非单位尺度、有限域提升及覆盖篡改回归。

use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_numeric::{
    IntegerSign, QuadraticBranch, RationalRef, field_integer, integer_from_parts,
    natural_from_canonical_limbs, natural_gcd_capacity,
};
use cosmos_polynomial::{Polynomial, Roots, Workspace, check_low_degree_coverage, low_degree_candidates, low_degree_words};

const CANCEL: CancellationToken<'static> = CancellationToken::empty();
const WIDTH: usize = 18;

fn source<'a>(buffer: &'a mut [u32], coefficients: &[i32], width: usize) -> Polynomial<'a> {
    let mut p = Polynomial::new(buffer, coefficients.len(), width, CANCEL).unwrap();
    for (i, &c) in coefficients.iter().enumerate() {
        let magnitude = [c.unsigned_abs()];
        let sign = match c.cmp(&0) {
            core::cmp::Ordering::Equal => IntegerSign::Zero,
            core::cmp::Ordering::Greater => IntegerSign::Positive,
            core::cmp::Ordering::Less => IntegerSign::Negative,
        };
        let limbs = if c == 0 { &[][..] } else { &magnitude };
        p.set(i, &field_integer(sign, limbs, CANCEL).unwrap(), CANCEL).unwrap();
    }
    p
}

fn storage(n: usize, width: usize) -> Vec<u32> {
    vec![0; low_degree_words(n, width).unwrap()]
}

fn assert_fraction(value: &RationalRef<'_, '_>, numerator: u32, denominator: u32) {
    assert!(matches!(value.numerator().sign(), IntegerSign::Positive));
    assert_eq!(value.numerator().magnitude().limbs(), [numerator]);
    assert_eq!(value.denominator().limbs(), [denominator]);
}

fn assert_half_and_signed_sqrt_two(roots: &Roots<'_>) {
    assert_eq!(roots.len(), 3);
    let mut found = (false, false, false);
    for i in 0..roots.len() {
        let r = roots.get(i, CANCEL).unwrap();
        match (r.radicand, r.branch) {
            (None, None) => {
                assert_fraction(&r.center, 1, 2);
                found.0 = true;
            }
            (Some(delta), Some(branch)) => {
                assert!(matches!(r.center.numerator().sign(), IntegerSign::Zero));
                assert_fraction(&delta, 2, 1);
                match branch {
                    QuadraticBranch::Negative => found.1 = true,
                    QuadraticBranch::Positive => found.2 = true,
                }
            }
            _ => panic!("实根分支与根内数不一致"),
        }
    }
    assert_eq!(found, (true, true, true));
}

#[test]
fn repeated_nonmonic_and_split_quadratic() {
    // (2X−1)²(X²−2)(X²+1)。p=5 时 1/2 和 X²+1 的根重叠，p=7 时与 X²−2 重叠。
    let mut input = [0; 7 * (2 * WIDTH + 2)];
    let h = source(&mut input, &[-2, 8, -9, 4, -3, -4, 4], WIDTH);
    let mut area = storage(7, WIDTH);
    let mut check_area = storage(7, WIDTH);
    let mut work = [0; 20 * 3 * WIDTH];
    let mut ws = Workspace::new(&mut work, WIDTH, 3 * WIDTH, CANCEL).unwrap();
    let result = low_degree_candidates(&h, 31, &mut area, &mut ws).unwrap();
    let proof = result.coverage();
    assert_eq!(proof.prime, Some(11));
    assert_eq!((proof.linear, proof.quadratic), (1, 2));
    assert_fraction(&proof.meta.coefficient(0, CANCEL).unwrap(), 4, 1);
    assert_eq!(proof.g.len(CANCEL).unwrap(), 2);
    assert_half_and_signed_sqrt_two(result.roots());
    let checked = check_low_degree_coverage(&h, proof, 31, &mut check_area, &mut ws).unwrap();
    assert_half_and_signed_sqrt_two(&checked);
}

#[test]
fn p5_recombines_two_distinct_linears() {
    // p=5 下，X²−2 不可约，X²+1 分裂。前者给两个实根，后者没有实分支。
    let mut input = [0; 5 * (2 * WIDTH + 2)];
    let h = source(&mut input, &[-2, 0, -1, 0, 1], WIDTH);
    let mut area = storage(5, WIDTH);
    let mut check_area = storage(5, WIDTH);
    let mut work = [0; 20 * 3 * WIDTH];
    let mut ws = Workspace::new(&mut work, WIDTH, 3 * WIDTH, CANCEL).unwrap();
    let result = low_degree_candidates(&h, 5, &mut area, &mut ws).unwrap();
    let proof = result.coverage();
    assert_eq!(proof.prime, Some(5));
    assert_eq!((proof.linear, proof.quadratic), (2, 1));
    let modulus = proof.meta.coefficient(1, CANCEL).unwrap();
    let m = modulus.numerator().magnitude().limbs()[0];
    let a = proof.lifted.coefficient(0, CANCEL).unwrap();
    let b = proof.lifted.coefficient(2, CANCEL).unwrap();
    let a = a.numerator().magnitude().limbs()[0];
    let b = b.numerator().magnitude().limbs()[0];
    assert_eq!((a + b) % m, 0);
    assert_eq!((u64::from(a) * u64::from(b)) % u64::from(m), 1);
    assert_eq!(result.roots().len(), 2);
    assert_eq!(check_low_degree_coverage(&h, proof, 5, &mut check_area, &mut ws).unwrap().len(), 2);
}

#[test]
fn no_rational_low_degree_but_modular_factors_and_tampering() {
    let mut input = [0; 5 * (2 * WIDTH + 2)];
    let h = source(&mut input, &[1, 0, -10, 0, 1], WIDTH);
    let mut area = storage(5, WIDTH);
    let mut check_area = storage(5, WIDTH);
    let mut work = [0; 20 * 3 * WIDTH];
    let mut ws = Workspace::new(&mut work, WIDTH, 3 * WIDTH, CANCEL).unwrap();
    let result = low_degree_candidates(&h, 31, &mut area, &mut ws).unwrap();
    let proof = result.coverage();
    assert!(proof.linear + proof.quadratic > 0);
    assert!(result.roots().is_empty());
    assert!(check_low_degree_coverage(&h, proof, 31, &mut check_area, &mut ws).unwrap().is_empty());

    let mut bad = result.coverage();
    bad.linear += 1;
    assert_eq!(check_low_degree_coverage(&h, bad, 31, &mut check_area, &mut ws).err().unwrap().code, ErrorCode::CandidateRejected);
    let mut bad = result.coverage();
    bad.prime = Some(4);
    assert_eq!(check_low_degree_coverage(&h, bad, 31, &mut check_area, &mut ws).err().unwrap().code, ErrorCode::CandidateRejected);

    let mut bad_tail_data = [0; 5 * (2 * WIDTH + 2)];
    let bad_tail = source(&mut bad_tail_data, &[2, 1], WIDTH);
    let mut bad = result.coverage();
    bad.tail = &bad_tail;
    assert_eq!(check_low_degree_coverage(&h, bad, 31, &mut check_area, &mut ws).err().unwrap().code, ErrorCode::CandidateRejected);

    // 只改一个提升系数，保留模 p 种子与次数。整体乘积应拒绝。
    let good = result.coverage();
    let p = good.prime.unwrap();
    let index = if good.linear == 0 { 0 } else { 2 * (good.linear - 1) };
    let mut damaged_bytes = vec![0; Polynomial::words(10, WIDTH).unwrap()];
    let mut damaged = Polynomial::new(&mut damaged_bytes, 10, WIDTH, CANCEL).unwrap();
    for i in 0..good.lifted.len(CANCEL).unwrap() {
        damaged.set(i, &good.lifted.coefficient(i, CANCEL).unwrap(), CANCEL).unwrap();
    }
    let c = damaged.coefficient(index, CANCEL).unwrap();
    let c = c.numerator().magnitude().limbs().first().copied().unwrap_or(0);
    let m = good.meta.coefficient(1, CANCEL).unwrap();
    let m = m.numerator().magnitude().limbs()[0];
    let changed = [(c + p) % m];
    let replacement = if changed[0] == 0 {
        field_integer(IntegerSign::Zero, &[], CANCEL).unwrap()
    } else {
        field_integer(IntegerSign::Positive, &changed, CANCEL).unwrap()
    };
    damaged.set(index, &replacement, CANCEL).unwrap();
    let mut bad = result.coverage();
    bad.lifted = &damaged;
    assert_eq!(check_low_degree_coverage(&h, bad, 31, &mut check_area, &mut ws).err().unwrap().code, ErrorCode::CandidateRejected);

    let mut other_store = [0; 5 * (2 * WIDTH + 2)];
    let other = source(&mut other_store, &[2, 0, -10, 0, 1], WIDTH);
    assert_eq!(check_low_degree_coverage(&other, result.coverage(), 31, &mut check_area, &mut ws).err().unwrap().code, ErrorCode::CandidateRejected);
}

#[test]
fn rational_negative_content_repeated_root() {
    // −(2X−1)²/3 的本原整数多项式为 (2X−1)²，正首项尺度为 4。
    let mut input = [0; 3 * (2 * WIDTH + 2)];
    let mut h = Polynomial::new(&mut input, 3, WIDTH, CANCEL).unwrap();
    let denominator = natural_from_canonical_limbs(&[3], CANCEL).unwrap();
    for (i, (sign, magnitude)) in [(IntegerSign::Negative, 1), (IntegerSign::Positive, 4), (IntegerSign::Negative, 4)].into_iter().enumerate() {
        let words = [magnitude];
        let value = natural_from_canonical_limbs(&words, CANCEL).unwrap();
        let (cap, scratch) = natural_gcd_capacity(&value, &denominator).unwrap();
        let integer = integer_from_parts(sign, value, CANCEL).unwrap();
        let [mut a, mut b, mut c, mut d] = [[0; 4]; 4];
        let denominator = natural_from_canonical_limbs(&[3], CANCEL).unwrap();
        let rational = RationalRef::check_reduced_parts(integer, denominator, [&mut a, &mut b, &mut c, &mut d], &cap, &scratch, CANCEL).unwrap();
        h.set(i, &rational, CANCEL).unwrap();
    }
    let mut area = storage(3, WIDTH);
    let mut check_area = storage(3, WIDTH);
    let mut work = [0; 20 * 3 * WIDTH];
    let mut ws = Workspace::new(&mut work, WIDTH, 3 * WIDTH, CANCEL).unwrap();
    let result = low_degree_candidates(&h, 0, &mut area, &mut ws).unwrap();
    assert_eq!(result.coverage().prime, None);
    assert_fraction(&result.coverage().meta.coefficient(0, CANCEL).unwrap(), 4, 1);
    assert_eq!(result.roots().len(), 1);
    assert_fraction(&result.roots().get(0, CANCEL).unwrap().center, 1, 2);
    let checked = check_low_degree_coverage(&h, result.coverage(), 0, &mut check_area, &mut ws).unwrap();
    assert_fraction(&checked.get(0, CANCEL).unwrap().center, 1, 2);
}

#[test]
fn constant_zero_cancellation_and_short_are_distinct() {
    let mut constant = [0; 2 * WIDTH + 2];
    let constant = source(&mut constant, &[-17], WIDTH);
    let mut area = storage(1, WIDTH);
    let mut check_area = storage(1, WIDTH);
    let mut work = [0; 20 * 3 * WIDTH];
    let mut ws = Workspace::new(&mut work, WIDTH, 3 * WIDTH, CANCEL).unwrap();
    let result = low_degree_candidates(&constant, 0, &mut area, &mut ws).unwrap();
    assert!(result.roots().is_empty());
    assert!(check_low_degree_coverage(&constant, result.coverage(), 0, &mut check_area, &mut ws).unwrap().is_empty());
    let zero = Polynomial::new(&mut [], 0, WIDTH, CANCEL).unwrap();
    assert_eq!(low_degree_candidates(&zero, 0, &mut check_area, &mut ws).err().unwrap().code, ErrorCode::ContractMismatch);
    let short_len = check_area.len() - 1;
    assert_eq!(low_degree_candidates(&constant, 0, &mut check_area[..short_len], &mut ws).err().unwrap().code, ErrorCode::RepresentationCapacityExceeded);
    let state = CancellationState::new();
    let mut ws = Workspace::new(&mut work, WIDTH, 3 * WIDTH, state.token()).unwrap();
    state.request_cancel();
    assert_eq!(low_degree_candidates(&constant, 0, &mut check_area, &mut ws).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(check_low_degree_coverage(&constant, result.coverage(), 0, &mut check_area, &mut ws).err().unwrap().code, ErrorCode::Cancelled);
}

#[test]
fn wide_coefficients_and_degree_ten() {
    // (X²−2^161)(X^8+2X+2)，第二因子由 2 的 Eisenstein 判据不可约。
    let width = 136;
    let mut input = vec![0; Polynomial::words(11, width).unwrap()];
    let mut h = source(&mut input, &[0, 0, 2, 2, 0, 0, 0, 0, 0, 0, 1], width);
    for (i, v) in [(0, 4), (1, 4), (8, 2)] {
        let words = [0, 0, 0, 0, 0, v];
        let c = field_integer(IntegerSign::Negative, &words, CANCEL).unwrap();
        h.set(i, &c, CANCEL).unwrap();
    }
    let mut area = storage(11, width);
    let mut check_area = storage(11, width);
    let mut work = vec![0; Workspace::words(2 * width).unwrap()];
    let mut ws = Workspace::new(&mut work, width, 2 * width, CANCEL).unwrap();
    let time = std::time::Instant::now();
    let result = low_degree_candidates(&h, 31, &mut area, &mut ws).unwrap();
    let produced = time.elapsed();
    let proof = result.coverage();
    assert!(proof.meta.coefficient(1, CANCEL).unwrap().numerator().magnitude().limbs().len() >= 11);
    assert_eq!(result.roots().len(), 2);
    let time = std::time::Instant::now();
    let checked = check_low_degree_coverage(&h, proof, 31, &mut check_area, &mut ws).unwrap();
    let verified = time.elapsed();
    assert_eq!(checked.len(), 2);
    for i in 0..checked.len() {
        let root = checked.get(i, CANCEL).unwrap();
        let delta = root.radicand.unwrap();
        assert_eq!(delta.numerator().magnitude().limbs(), [0, 0, 0, 0, 0, 2]);
        assert_eq!(delta.denominator().limbs(), [1]);
    }
    println!("度十、162 位根内数、多字提升模数，生产 {:?}，覆盖复核 {:?}", produced, verified);
}

#[test]
fn p7_split_positive_quadratic_gives_both_branches() {
    // (X²−2)(X²+1)(X−2)，模 5 的线性根重叠，模 7 的 X²−2 分裂。
    let mut input = [0; 6 * (2 * WIDTH + 2)];
    let h = source(&mut input, &[4, -2, 2, -1, -2, 1], WIDTH);
    let mut area = storage(6, WIDTH);
    let mut check_area = storage(6, WIDTH);
    let mut work = [0; 20 * 3 * WIDTH];
    let mut ws = Workspace::new(&mut work, WIDTH, 3 * WIDTH, CANCEL).unwrap();
    assert_eq!(low_degree_candidates(&h, 5, &mut area, &mut ws).err().unwrap().code, ErrorCode::BudgetExceeded);
    let result = low_degree_candidates(&h, 7, &mut area, &mut ws).unwrap();
    let proof = result.coverage();
    assert_eq!(proof.prime, Some(7));
    assert_eq!((proof.linear, proof.quadratic), (3, 1));
    let checked = check_low_degree_coverage(&h, proof, 7, &mut check_area, &mut ws).unwrap();
    let mut negative = false;
    let mut positive = false;
    let mut rational = false;
    assert_eq!(checked.len(), 3);
    for i in 0..checked.len() {
        let root = checked.get(i, CANCEL).unwrap();
        if let Some(rad) = root.radicand {
            assert_fraction(&rad, 2, 1);
            assert!(matches!(root.center.numerator().sign(), IntegerSign::Zero));
            match root.branch.unwrap() {
                QuadraticBranch::Negative => negative = true,
                QuadraticBranch::Positive => positive = true,
            }
        } else {
            assert_fraction(&root.center, 2, 1);
            rational = true;
        }
    }
    assert!(negative && positive && rational);
}

#[test]
fn complete_product_without_low_degree_split_is_rejected() {
    let mut input = [0; 5 * (2 * WIDTH + 2)];
    let h = source(&mut input, &[-2, 0, -1, 0, 1], WIDTH);
    let mut area = storage(5, WIDTH);
    let mut check_area = storage(5, WIDTH);
    let mut work = [0; 20 * 3 * WIDTH];
    let mut ws = Workspace::new(&mut work, WIDTH, 3 * WIDTH, CANCEL).unwrap();
    let result = low_degree_candidates(&h, 5, &mut area, &mut ws).unwrap();
    let mut bad = result.coverage();
    let m = bad.meta.coefficient(1, CANCEL).unwrap().numerator().magnitude().limbs()[0] as i32;
    let mut data = [0; 5 * (2 * WIDTH + 2)];
    let tail = source(&mut data, &[m - 2, 0, m - 1, 0, 1], WIDTH);
    let empty = Polynomial::new(&mut [], 0, WIDTH, CANCEL).unwrap();
    bad.linear = 0;
    bad.quadratic = 0;
    bad.lifted = &empty;
    bad.tail = &tail;
    // 保持 tail=Q mod M 的完整乘积，但将低次块藏在 tail 中。
    assert_eq!(check_low_degree_coverage(&h, bad, 5, &mut check_area, &mut ws).err().unwrap().code, ErrorCode::CandidateRejected);
}

#[test]
fn characteristic_two_seed_and_negative_discriminant() {
    let mut input = [0; 4 * (2 * WIDTH + 2)];
    let h = source(&mut input, &[1, 0, 0, 1], WIDTH);
    let mut area = storage(4, WIDTH);
    let mut check_area = storage(4, WIDTH);
    let mut work = [0; 20 * 3 * WIDTH];
    let mut ws = Workspace::new(&mut work, WIDTH, 3 * WIDTH, CANCEL).unwrap();
    let produced = low_degree_candidates(&h, 2, &mut area, &mut ws).unwrap();
    let proof = produced.coverage();
    assert_eq!(proof.prime, Some(2));
    assert_eq!((proof.linear, proof.quadratic), (1, 1));
    let roots = check_low_degree_coverage(&h, proof, 2, &mut check_area, &mut ws).unwrap();
    assert_eq!(roots.len(), 1);
    let root = roots.get(0, CANCEL).unwrap();
    assert!(root.radicand.is_none());
    assert!(matches!(root.center.numerator().sign(), IntegerSign::Negative));
    assert_eq!(root.center.numerator().magnitude().limbs(), [1]);
}

#[test]
fn deeper_prime_power_is_valid_but_small_or_non_power_is_rejected() {
    // 构造各种 M 下相同一二次因子的完整模乘积，让模数本身成为唯一判别项。
    let mut input = [0; 4 * (2 * WIDTH + 2)];
    let h = source(&mut input, &[1, 0, 0, 1], WIDTH);
    let mut area = storage(4, WIDTH);
    let mut check_area = storage(4, WIDTH);
    let mut work = [0; 20 * 3 * WIDTH];
    let mut ws = Workspace::new(&mut work, WIDTH, 3 * WIDTH, CANCEL).unwrap();
    let produced = low_degree_candidates(&h, 2, &mut area, &mut ws).unwrap();
    assert_eq!(produced.coverage().meta.coefficient(1, CANCEL).unwrap().numerator().magnitude().limbs(), [64]);
    for modulus in [128, 32, 96, 65] {
        let mut meta = [0; 2 * (2 * WIDTH + 2)];
        let meta = source(&mut meta, &[1, modulus], WIDTH);
        let mut lifted = [0; 4 * (2 * WIDTH + 2)];
        let lifted = source(&mut lifted, &[1, 0, 1, modulus - 1], WIDTH);
        let mut proof = produced.coverage();
        proof.meta = &meta;
        proof.lifted = &lifted;
        let result = check_low_degree_coverage(&h, proof, 2, &mut check_area, &mut ws);
        if modulus == 128 {
            let roots = result.unwrap();
            assert_eq!(roots.len(), 1);
            let root = roots.get(0, CANCEL).unwrap();
            assert!(root.radicand.is_none());
            assert!(matches!(root.center.numerator().sign(), IntegerSign::Negative));
            assert_eq!(root.center.numerator().magnitude().limbs(), [1]);
            assert_eq!(root.center.denominator().limbs(), [1]);
        } else {
            assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
        }
    }

    // M=2^96。较深记录可能比当前工作区允许的实际整数宽度更大。
    let mut meta_data = [0; 2 * (2 * WIDTH + 2)];
    let mut meta = source(&mut meta_data, &[1, 0], WIDTH);
    let m = field_integer(IntegerSign::Positive, &[0, 0, 0, 1], CANCEL).unwrap();
    meta.set(1, &m, CANCEL).unwrap();
    let mut lifted_data = [0; 4 * (2 * WIDTH + 2)];
    let mut lifted = source(&mut lifted_data, &[1, 0, 1, 0], WIDTH);
    let m_minus_one = field_integer(IntegerSign::Positive, &[u32::MAX; 3], CANCEL).unwrap();
    lifted.set(3, &m_minus_one, CANCEL).unwrap();
    let deep_proof = || {
        let mut proof = produced.coverage();
        proof.meta = &meta;
        proof.lifted = &lifted;
        proof
    };
    let roots = check_low_degree_coverage(&h, deep_proof(), 2, &mut check_area, &mut ws).unwrap();
    let root = roots.get(0, CANCEL).unwrap();
    assert_eq!(roots.len(), 1);
    assert!(matches!(root.center.numerator().sign(), IntegerSign::Negative));
    assert_eq!(root.center.numerator().magnitude().limbs(), [1]);
    let mut short_work = [0; 20 * 3];
    let mut short_ws = Workspace::new(&mut short_work, WIDTH, 3, CANCEL).unwrap();
    let error = check_low_degree_coverage(&h, deep_proof(), 2, &mut check_area, &mut short_ws).err().unwrap();
    assert_eq!(error.code, ErrorCode::RepresentationCapacityExceeded);

}
