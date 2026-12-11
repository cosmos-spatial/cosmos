//! 在真实四字写入/Natural/Integer 接缝请求取消，不冒称 binder 内部调度注入。

use cosmos_foundation::{CancellationState, Error, ErrorCode};
use crate::{IntegerSign, natural_from_canonical_limbs, integer_from_parts};
use super::super::{write_i128_magnitude, i128_prefix};

#[test]
fn real_factory_seams_return_cancellation_without_successful_half_value() {
    {
        let state = CancellationState::new();
        let mut storage = [u32::MAX; 4];
        let used = write_i128_magnitude(1_u128 << 127, &mut storage).unwrap();
        assert_eq!(storage, [0, 0, 0, 0x8000_0000]);
        state.request_cancel();
        let limbs = i128_prefix(&storage, used).unwrap();
        match natural_from_canonical_limbs(limbs, state.token()) {
            Ok(_) => panic!("写入后取消不得交付 NaturalRef"),
            Err(error) => assert_eq!(error, Error::new(ErrorCode::Cancelled)),
        }
    }
    {
        let state = CancellationState::new();
        let mut storage = [u32::MAX; 4];
        let used = write_i128_magnitude(1_u128 << 127, &mut storage).unwrap();
        let limbs = i128_prefix(&storage, used).unwrap();
        let natural = natural_from_canonical_limbs(limbs, state.token()).unwrap();
        assert_eq!(natural.bit_len(), 128);
        state.request_cancel();
        match integer_from_parts(IntegerSign::Negative, natural, state.token()) {
            Ok(_) => panic!("Natural 后取消不得交付 IntegerRef"),
            Err(error) => assert_eq!(error, Error::new(ErrorCode::Cancelled)),
        }
    }
}
