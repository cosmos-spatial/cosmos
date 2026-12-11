//! 手列位权与容量期望，不把超过 u128 的完整值折叠成固定字宽 oracle。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,Result};
use crate::{NaturalCapacity,natural_from_canonical_limbs,compare_natural};

fn error<T>(value: Result<T>, code: ErrorCode) {
    match value {
        Err(error) => { assert_eq!(error.code,code); assert_eq!(error.stage,None); assert_eq!(error.input_index,None); }
        Ok(_) => panic!("预期失败却成功"),
    }
}

#[test]
fn canonical_values_and_exact_bit_lengths() {
    for (limbs,bits) in [(&[][..],1),(&[1][..],1),(&[u32::MAX][..],32),
        (&[0,1][..],33),(&[0,0,0,0,1][..],129)] {
        let value = natural_from_canonical_limbs(limbs,CancellationToken::empty()).unwrap();
        assert_eq!(value.bit_len(),bits);
        assert!(core::ptr::eq(value.limbs(),limbs));
        assert_eq!(compare_natural(&value,&value,CancellationToken::empty()),Ok(Ordering::Equal));
    }
    error(natural_from_canonical_limbs(&[0],CancellationToken::empty()),ErrorCode::InternalInvariantViolation);
    error(natural_from_canonical_limbs(&[1,0],CancellationToken::empty()),ErrorCode::InternalInvariantViolation);
}

#[test]
fn comparison_uses_lengths_and_highest_difference_without_truncation() {
    for (left,right,expected) in [(&[0,0,0,0,1][..],&[][..],Ordering::Greater),
        (&[u32::MAX][..],&[0,1][..],Ordering::Less),
        (&[u32::MAX,1][..],&[0,2][..],Ordering::Less),
        (&[2,7][..],&[1,7][..],Ordering::Greater),(&[9,9][..],&[9,9][..],Ordering::Equal)] {
        let left = natural_from_canonical_limbs(left,CancellationToken::empty()).unwrap();
        let right = natural_from_canonical_limbs(right,CancellationToken::empty()).unwrap();
        assert_eq!(compare_natural(&left,&right,CancellationToken::empty()),Ok(expected));
        assert_eq!(compare_natural(&right,&left,CancellationToken::empty()),Ok(expected.reverse()));
    }
    let left = [1_u32;257];
    let mut right = [1_u32;257];
    right[0] = 2;
    let a = natural_from_canonical_limbs(&left,CancellationToken::empty()).unwrap();
    let b = natural_from_canonical_limbs(&right,CancellationToken::empty()).unwrap();
    assert_eq!(compare_natural(&a,&b,CancellationToken::empty()),Ok(Ordering::Less));
    assert_eq!(compare_natural(&b,&a,CancellationToken::empty()),Ok(Ordering::Greater));
    let equal = natural_from_canonical_limbs(&left,CancellationToken::empty()).unwrap();
    assert_eq!(compare_natural(&a,&equal,CancellationToken::empty()),Ok(Ordering::Equal));
}

#[test]
fn cancellation_precedes_empty_invalid_and_unequal_lengths() {
    let state = CancellationState::new(); state.request_cancel();
    error(natural_from_canonical_limbs(&[],state.token()),ErrorCode::Cancelled);
    error(natural_from_canonical_limbs(&[0],state.token()),ErrorCode::Cancelled);
    let zero = natural_from_canonical_limbs(&[],CancellationToken::empty()).unwrap();
    let one = natural_from_canonical_limbs(&[1],CancellationToken::empty()).unwrap();
    error(compare_natural(&zero,&one,state.token()),ErrorCode::Cancelled);
    error(compare_natural(&zero,&zero,state.token()),ErrorCode::Cancelled);
}

#[test]
fn capacity_is_checked_and_max_only_plans() {
    error(NaturalCapacity::for_max_bits(0),ErrorCode::InternalInvariantViolation);
    for bits in [1_u64,31,32,33,u64::MAX] {
        let capacity = NaturalCapacity::for_max_bits(bits).unwrap();
        let expected_limbs = ((bits as u128)+31)/32;
        let expected_bytes = expected_limbs*(core::mem::size_of::<u32>() as u128);
        assert_eq!(capacity.max_bits(),bits);
        assert_eq!(capacity.limb_capacity() as u128,expected_limbs);
        let layout = capacity.allocation_layout();
        assert_eq!(layout.capacity() as u128,expected_limbs);
        assert_eq!(layout.allocation_bytes() as u128,expected_bytes);
        if bits == u64::MAX {
            assert_eq!(expected_limbs,1_u128<<59); assert_eq!(expected_bytes,1_u128<<61);
            std::println!("RBF08B_CAPACITY_MAX bits={bits} limbs={expected_limbs} bytes={expected_bytes} 未申请");
        }
    }
}
