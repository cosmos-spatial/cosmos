//! 各来源和子链未知、父加子溢出及完整类型乘加边界。
use super::super::{
    arithmetic::frame, rational_normalization as r, rational_normalization_query as q,
};
#[test]
fn normalization_sources_and_each_parent_child_are_strict() {
    for i in 0..15 {
        let mut l = q::inputs();
        match i {
            0 => l.numeric = None,
            1 => l.error = None,
            2 => l.bit = None,
            3 => l.binary = None,
            4 => l.capacity = None,
            5 => l.max = None,
            6 => l.limb = None,
            7 => l.len = None,
            8 => l.observe = None,
            9 => l.limbs = None,
            10 => l.integer = None,
            11 => l.division = None,
            12 => l.gcd = None,
            13 => l.copy = None,
            14 => l.prefix = None,
            _ => unreachable!(),
        }
        assert_eq!(q::compute(&l), None);
    }
    for (f, n, h) in [
        (r::bits as fn(&[Option<u64>]) -> Option<u64>, 4, 2),
        (r::plan, 2, 3),
        (r::check, 5, 4),
        (r::exact, 4, 5),
        (r::normalize, 9, 6),
        (r::copy_normalized, 4, 7),
    ] {
        for i in 0..n {
            let mut c = std::vec![Some(100000);n];
            c[i] = None;
            assert_eq!(f(&c), None);
        }
        let held = u64::try_from(super::reference::model().held[h]).unwrap();
        assert_eq!(f(&[Some(u64::MAX - held)]), Some(u64::MAX));
        assert_eq!(f(&[Some(u64::MAX - held + 1)]), None);
    }
    assert_eq!(frame(&[(2, Some(u64::MAX))], &[]), None);
    assert_eq!(frame(&[(1, Some(u64::MAX)), (1, Some(1))], &[]), None);
    assert_eq!(frame(&[(0, None)], &[]), None);
}
