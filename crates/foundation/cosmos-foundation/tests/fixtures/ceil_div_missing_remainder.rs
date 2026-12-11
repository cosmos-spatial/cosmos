//! 隔离 RED 替身：故意遗漏非零余数的向上补一。
//! 只由 rustc --test 编译，不参与正常 Cargo 测试发现。

fn checked_ceil_div(n: u64, d: u64) -> Option<u64> {
    n.checked_div(d)
}

#[test]
fn ceil_div_rounds_up_nonzero_remainder() {
    assert_eq!(checked_ceil_div(7, 3), Some(3));
}
