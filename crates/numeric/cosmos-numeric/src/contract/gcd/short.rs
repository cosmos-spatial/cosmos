//! 双方固定宽度边界、从通用余数进入尾段和短尾写回取消。

use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};

use crate::{
    NaturalCapacity, gcd_natural, natural_from_canonical_limbs,
    gcd_short::{finish_short, gcd_short},
};

fn exact(left: &[u32], right: &[u32], expected: &[u32]) {
    const DIRTY: u32 = 0xabad_1dea;
    let token = CancellationToken::empty();
    let left = natural_from_canonical_limbs(left, token).unwrap();
    let right = natural_from_canonical_limbs(right, token).unwrap();
    let capacity = NaturalCapacity::for_max_bits(161).unwrap();
    let mut output = [DIRTY; 6];
    let mut x = [DIRTY; 6];
    let mut y = [DIRTY; 6];
    let mut r = [DIRTY; 6];
    let answer = gcd_natural(
        &left, &right, &mut output, &mut x, &mut y, &mut r,
        &capacity, &capacity, token,
    ).unwrap();
    assert_eq!(answer.limbs(), expected);
    assert!(output[expected.len()..].iter().all(|&word| word == DIRTY));
}

#[test]
fn exact_short_boundary_and_wide_to_short_preserve_high_digits() {
    exact(&[u32::MAX; 2], &[u32::MAX; 2], &[u32::MAX; 2]);
    exact(&[2, 0, 2], &[1, 0, 1], &[1, 0, 1]);
    exact(&[u32::MAX; 4], &[u32::MAX; 4], &[u32::MAX; 4]);
    exact(&[], &[1, 0, 0, 1], &[1, 0, 0, 1]);
    exact(&[1, 0, 0, 1], &[], &[1, 0, 0, 1]);
    exact(&[], &[], &[]);

    // B=2^32，D=B^3+1。首轮 (B+1)D mod (2D) 得到 D，
    // 下一轮操作数均缩到四字。交换入参也必须得到同一 GCD。
    exact(&[1, 1, 0, 1, 1], &[2, 0, 0, 2], &[1, 0, 0, 1]);
    exact(&[2, 0, 0, 2], &[1, 1, 0, 1, 1], &[1, 0, 0, 1]);
    // 2^96 mod 6 得到 4，后续降到 u64，最终 GCD 为 2。
    exact(&[0, 0, 0, 1], &[6], &[2]);
}

#[test]
fn short_observes_cancellation_in_both_widths_and_before_commit() {
    let state = CancellationState::new();
    state.request_cancel();
    let cancel = state.token();
    for used in [2, 4] {
        let mut x = [1, 2, 3, 4, 5];
        let y = [9, 1, 0, 1, 5];
        let error = gcd_short(&mut x, &y, used, used, cancel).unwrap_err();
        assert_eq!((error.code, error.stage, error.input_index), (ErrorCode::Cancelled, None, None));
        assert_eq!(x, [1, 2, 3, 4, 5]);
    }

    let mut output = [9];
    let value = u128::from(u64::MAX);
    let error = finish_short(value, &mut output, cancel).unwrap_err();
    assert_eq!((error.code, error.stage, error.input_index), (ErrorCode::Cancelled, None, None));
    assert_eq!(output, [9]);
    let error = finish_short(value, &mut output, CancellationToken::empty()).unwrap_err();
    assert_eq!(error.code, ErrorCode::InternalInvariantViolation);
    assert_eq!(output, [9]);
}
