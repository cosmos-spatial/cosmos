use super::{Range, Equal, Greater};
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::IntegerSign::{Negative, Positive};

fn ratio(n: &[u32], d: &[u32], negative: bool) -> Range {
    Range::rational(RationalInputLimbs { sign: if negative { Negative } else { Positive },
        numerator: n, denominator: d }).unwrap()
}

#[test]
fn directed_bounds_round_negative_and_positive_ratios_and_roots() {
    let a = ratio(&[1], &[3], false);
    let b = ratio(&[1], &[3], true);
    assert_eq!(a.fixed(), Some([5_592_405, 5_592_406]));
    assert_eq!(b.fixed(), Some([-5_592_406, -5_592_405]));
    let two = ratio(&[2], &[1], false);
    assert_eq!(two.sqrt().unwrap().fixed(), Some([23_726_566, 23_726_567]));
    let exact = ratio(&[1], &[64], false).sqrt().unwrap();
    assert_eq!(exact.compare(ratio(&[1], &[8], false)), Some(Equal));
    assert_eq!(a.add(b).unwrap().compare(Range::ZERO), None);
    assert!(Range::ONE.div(a.add(b).unwrap()).is_none());
}

#[test]
fn powers_preserve_positive_underflow_scale_and_never_saturate_space_bounds() {
    let tiny = Range::normalize([1, 1], -2_000).unwrap();
    assert_eq!(tiny.compare(Range::ZERO), Some(Greater));
    assert_eq!(tiny.fixed(), Some([0, 1]));
    assert_eq!(tiny.neg().fixed(), Some([-1, 0]));
    let adds = Range::ONE.add(tiny).unwrap();
    assert_eq!(adds.compare(Range::ONE), None);
    assert_eq!(adds.fixed(), Some([1 << 24, (1 << 24) + 1]));
    let huge = Range::normalize([1, 1], 2_000).unwrap();
    assert_eq!(huge.compare(Range::ONE), Some(Greater));
    assert_eq!(huge.fixed(), None);
    let almost = Range::normalize([1, 1], i64::MAX - 200).unwrap();
    assert!(almost.mul(almost).is_none());
    assert_eq!(almost.add(tiny).unwrap().compare(Range::ZERO), Some(Greater));
}

#[test]
fn truncated_leading_words_leave_exact_order_unresolved() {
    let a = ratio(&[0, 0, 1 << 16], &[1], false);
    let b = ratio(&[1, 0, 1 << 16], &[1], false);
    assert_eq!(a.compare(b), None);
    let high = ratio(&[0, 0, 1 << 17], &[1], false);
    assert_eq!(high.compare(b), Some(Greater));
}
