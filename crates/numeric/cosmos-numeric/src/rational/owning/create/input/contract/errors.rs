//! 准确外部错误、取消优先、dirty 写前保持及受检前缀边界。

use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, ErrorStage};
use super::super::{bind_i128, check_external_denominator, i128_prefix};

#[test]
fn denominator_preserves_exact_zero_error_negative_domain_and_cancel_priority() {
    // 本父没有分子参数，因此原始分子为零也不会豁免此检查。
    let error = check_external_denominator(0, CancellationToken::empty()).unwrap_err();
    assert_eq!(error, Error { code: ErrorCode::ContractMismatch, stage: Some(ErrorStage::InputValidation), input_index: None });
    for denominator in [-1, i128::MIN, 1, i128::MAX] {
        assert!(check_external_denominator(denominator, CancellationToken::empty()).is_ok());
    }
    let state = CancellationState::new();
    state.request_cancel();
    for denominator in [0, i128::MIN] {
        assert_eq!(check_external_denominator(denominator, state.token()).unwrap_err(), Error::new(ErrorCode::Cancelled));
    }
}

#[test]
fn pre_cancelled_bind_preserves_dirty_array_and_prefix_checks_actual_bounds() {
    let state = CancellationState::new();
    state.request_cancel();
    for value in [0, i128::MIN] {
        let mut storage = [u32::MAX; 4];
        match bind_i128(value, &mut storage, state.token()) {
            Ok(_) => panic!("已取消的绑定不得形成整数"),
            Err(error) => assert_eq!(error, Error::new(ErrorCode::Cancelled)),
        }
        assert_eq!(storage, [u32::MAX; 4]);
    }
    let storage = [7, 0, 0, 0];
    assert_eq!(i128_prefix(&storage, 5).unwrap_err(), Error::new(ErrorCode::InternalInvariantViolation));
    assert_eq!(storage, [7, 0, 0, 0]);
    let empty = i128_prefix(&storage, 0).unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.as_ptr(), storage.as_ptr());
    assert_eq!(i128_prefix(&storage, 4).unwrap(), &storage);
}
