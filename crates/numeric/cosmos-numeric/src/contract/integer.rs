//! 有符号借用桥接的严格表示、独立顺序、多字及入口取消验证。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use crate::{IntegerRef, IntegerSign, NaturalRef, compare_integer, integer_from_parts, natural_from_canonical_limbs};

fn value(sign: IntegerSign, limbs: &[u32]) -> IntegerRef<'_> {
    let magnitude = natural_from_canonical_limbs(limbs, CancellationToken::empty()).unwrap();
    integer_from_parts(sign, magnitude, CancellationToken::empty()).unwrap()
}

#[test]
fn strict_zero_and_original_borrow_are_preserved() {
    for sign in [IntegerSign::Negative,IntegerSign::Zero,IntegerSign::Positive] {
        for backing in [&[][..],&[1_u32][..]] {
            let natural = natural_from_canonical_limbs(backing, CancellationToken::empty()).unwrap();
            let pointer = NaturalRef::limbs(&natural).as_ptr();
            let bits = NaturalRef::bit_len(&natural);
            let expected_valid = matches!(sign,IntegerSign::Zero) == backing.is_empty();
            match integer_from_parts(sign,natural,CancellationToken::empty()) {
                Ok(integer) => {
                    assert!(expected_valid);
                    assert!(matches!((sign,IntegerRef::sign(&integer)),
                        (IntegerSign::Negative,IntegerSign::Negative) | (IntegerSign::Zero,IntegerSign::Zero) |
                        (IntegerSign::Positive,IntegerSign::Positive)));
                    let magnitude = IntegerRef::magnitude(&integer);
                    assert_eq!(magnitude.limbs(),backing);
                    assert_eq!(magnitude.limbs().as_ptr(),pointer);
                    assert_eq!(magnitude.bit_len(),bits);
                }
                Err(error) => {
                    assert!(!expected_valid);
                    assert_eq!(error.code,ErrorCode::InternalInvariantViolation);
                    assert_eq!(error.stage,None);
                    assert_eq!(error.input_index,None);
                }
            }
            assert!(backing.is_empty() || backing == [1]);
        }
    }
}

#[test]
fn all_sign_directions_match_independent_i128() {
    let samples = [(-2_i128,IntegerSign::Negative,&[2_u32][..]),(-1,IntegerSign::Negative,&[1][..]),
        (0,IntegerSign::Zero,&[][..]),(1,IntegerSign::Positive,&[1][..]),(2,IntegerSign::Positive,&[2][..])];
    for (left_value,left_sign,left_limbs) in samples {
        for (right_value,right_sign,right_limbs) in samples {
            let left = value(left_sign,left_limbs);
            let right = value(right_sign,right_limbs);
            assert_eq!(compare_integer(&left,&right,CancellationToken::empty()).unwrap(),
                left_value.cmp(&right_value),"左={left_value}；右={right_value}");
        }
    }
}

#[test]
fn true_multiword_orders_and_shared_negative_equality() {
    // 位权直接给出2^128与2^128−1，以及2^128+1与2^128+2，不投影到u128。
    let power = [0_u32,0,0,0,1];
    let below = [u32::MAX;4];
    let plus_one = [1_u32,0,0,0,1];
    let plus_two = [2_u32,0,0,0,1];
    for (sign,power_order,low_order) in [
        (IntegerSign::Positive,Ordering::Greater,Ordering::Less),
        (IntegerSign::Negative,Ordering::Less,Ordering::Greater),
    ] {
        let a = value(sign,&power);
        let b = value(sign,&below);
        assert_eq!(compare_integer(&a,&b,CancellationToken::empty()).unwrap(),power_order);
        let c = value(sign,&plus_one);
        let d = value(sign,&plus_two);
        assert_eq!(compare_integer(&c,&d,CancellationToken::empty()).unwrap(),low_order);
    }
    let left = value(IntegerSign::Negative,&plus_one);
    let right = value(IntegerSign::Negative,&plus_one);
    assert_eq!(left.magnitude().limbs().as_ptr(),right.magnitude().limbs().as_ptr());
    assert_eq!(compare_integer(&left,&right,CancellationToken::empty()).unwrap(),Ordering::Equal);
    assert_eq!(compare_integer(&left,&left,CancellationToken::empty()).unwrap(),Ordering::Equal);
}

#[test]
fn cancellation_precedes_validation_and_all_sign_comparisons() {
    let state = CancellationState::new();
    state.request_cancel();
    // 覆盖合法零、两种合法非零及三种非法符号/幅值配对，均必须先取消。
    for sign in [IntegerSign::Negative,IntegerSign::Zero,IntegerSign::Positive] {
        for backing in [&[][..],&[1_u32][..]] {
            let natural = natural_from_canonical_limbs(backing,CancellationToken::empty()).unwrap();
            match integer_from_parts(sign,natural,state.token()) {
                Err(error) => assert_eq!(error.code,ErrorCode::Cancelled),
                Ok(_) => panic!("已取消构造不得返回整数"),
            }
        }
    }
    let samples = [(IntegerSign::Negative,&[1_u32][..]),(IntegerSign::Zero,&[][..]),(IntegerSign::Positive,&[1][..])];
    for (left_sign,left_limbs) in samples {
        for (right_sign,right_limbs) in samples {
            let left = value(left_sign,left_limbs);
            let right = value(right_sign,right_limbs);
            assert_eq!(compare_integer(&left,&right,state.token()).unwrap_err().code,ErrorCode::Cancelled);
        }
    }
}
