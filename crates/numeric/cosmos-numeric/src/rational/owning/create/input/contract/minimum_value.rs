//! 将原 RED 的同一最小负数目标接到真实 bind_i128；不保留错误候选分支。

use std::io::{self, Write};
use cosmos_foundation::CancellationToken;
use super::super::bind_i128;

fn actual_magnitude(value: i128) -> Option<u128> {
    let mut storage = [u32::MAX; 4];
    let actual = match bind_i128(value, &mut storage, CancellationToken::empty()) {
        Ok(actual) => actual,
        Err(_) => return None,
    };
    Some(actual.magnitude().limbs().iter().rev().fold(0_u128, |prefix, &limb| (prefix << 32) | u128::from(limb)))
}

fn require_setup(condition: bool, detail: &str) {
    if !condition { panic!("I128_RED_SETUP_ERROR: {detail}"); }
}

#[test]
fn minimum_signed_value_must_be_accepted() {
    require_setup(actual_magnitude(0) == Some(0), "零正控制");
    require_setup(actual_magnitude(-1) == Some(1), "负一正控制");
    require_setup(actual_magnitude(i128::MAX) == Some(i128::MAX as u128), "最大正数正控制");
    let reference = i128::MIN.unsigned_abs();
    let exact_minimum_magnitude = 1_u128 << 127;
    require_setup(reference == exact_minimum_magnitude, "独立 unsigned_abs 参考");
    require_setup(exact_minimum_magnitude == 170141183460469231731687303715884105728_u128, "精确十进制常量");
    let mut output = io::stdout().lock();
    output.write_all(b"I128_RED_READY\n").unwrap_or_else(|error| panic!("I128_RED_OUTPUT_ERROR: {error}"));
    output.flush().unwrap_or_else(|error| panic!("I128_RED_OUTPUT_ERROR: {error}"));
    drop(output);
    let actual = actual_magnitude(i128::MIN);
    assert_eq!(actual, Some(reference), "I128_RED_MINIMUM");
}
