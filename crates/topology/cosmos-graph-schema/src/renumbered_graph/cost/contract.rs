//! 实际const组合器的严格未知与溢出行为，不是格式/计数或快照门禁。

#[test]
fn non_dominant_none_zero_times_none_and_checked_overflow(){
    use super::arithmetic::{sum,maximum};
    assert_eq!(maximum(&[Some(u64::MAX),None,Some(1)]),None);
    assert_eq!(sum(&[(0,None)]),None);
    assert_eq!(sum(&[(2,Some(u64::MAX))]),None);
    assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
    assert_eq!(sum(&[(0,Some(u64::MAX)),(1,Some(7))]),Some(7));
    assert_eq!(maximum(&[Some(0),Some(7),Some(2)]),Some(7));
}
