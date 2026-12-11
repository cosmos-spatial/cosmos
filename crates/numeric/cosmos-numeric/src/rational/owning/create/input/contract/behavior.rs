//! 以标准无符号参考重建实际规范字，不复用生产幅值或写入辅助生成期望。

use cosmos_foundation::CancellationToken;
use crate::{IntegerRef, IntegerSign};
use super::super::{bind_i128, write_i128_magnitude};

fn check_view(value: i128, actual: &IntegerRef<'_>) {
    let reference = value.unsigned_abs();
    assert!(match actual.sign() {
        IntegerSign::Zero => value == 0,
        IntegerSign::Negative => value < 0,
        IntegerSign::Positive => value > 0,
    });
    let magnitude = actual.magnitude();
    let limbs = magnitude.limbs();
    let reconstructed = limbs.iter().rev().fold(0_u128, |prefix, &limb| (prefix << 32) | u128::from(limb));
    assert_eq!(reconstructed, reference);
    let bits = if reference == 0 { 1 } else { 128 - reference.leading_zeros() };
    let used = if reference == 0 { 0 } else { (bits as usize + 31) / 32 };
    assert_eq!(magnitude.bit_len(), u64::from(bits));
    assert_eq!(limbs.len(), used);
    if let Some(&top) = limbs.last() { assert_ne!(top, 0); }
    assert_eq!(limbs.is_empty(), value == 0);
}

#[test]
fn eleven_signed_samples_have_exact_sign_canonical_limbs_and_bits() {
    let samples = [0_i128, 1, -1, (1_i128 << 32) - 1, -((1_i128 << 32) - 1),
        1_i128 << 32, -(1_i128 << 32), (1_i128 << 64) + 1,
        -((1_i128 << 96) + (1_i128 << 32) + 7), i128::MAX, i128::MIN];
    for value in samples {
        let mut storage = [u32::MAX; 4];
        {
            let actual = bind_i128(value, &mut storage, CancellationToken::empty()).unwrap();
            check_view(value, &actual);
        }
        let reference = value.unsigned_abs();
        for (index, &limb) in storage.iter().enumerate() {
            assert_eq!(u128::from(limb), (reference >> (32 * index)) & u128::from(u32::MAX));
        }
        match value {
            0 => assert_eq!(storage, [0, 0, 0, 0]),
            1 | -1 => assert_eq!(storage, [1, 0, 0, 0]),
            i128::MIN => assert_eq!(storage, [0, 0, 0, 0x8000_0000]),
            _ => (),
        }
    }
}

#[test]
fn real_writer_accepts_complete_u128_maximum() {
    let mut storage = [0; 4];
    let used = write_i128_magnitude(u128::MAX, &mut storage).unwrap();
    assert_eq!(used, 4);
    assert_eq!(storage, [u32::MAX, u32::MAX, u32::MAX, u32::MAX]);
}
