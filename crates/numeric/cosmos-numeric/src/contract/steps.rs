//! 真实比较单步的推进和取消，不复制算法循环或增加生产回调。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode};
use crate::{compare_step::compare_step,common::read_u32};

#[test]
fn progress_cancellation_and_remaining_limb_are_distinct() {
    let left = [1_u32;257]; let right = [1_u32;257];
    let state = CancellationState::new(); let mut next = 257;
    assert_eq!(compare_step(&left,&right,&mut next,state.token()),Ok(None));
    assert_eq!(next,1); state.request_cancel();
    assert_eq!(compare_step(&left,&right,&mut next,state.token()).unwrap_err().code,ErrorCode::Cancelled);
    assert_eq!(next,1);
    let fresh = CancellationState::new();
    assert_eq!(compare_step(&left,&right,&mut next,fresh.token()),Ok(Some(Ordering::Equal)));
    assert_eq!(next,0);
    let mut differing = [1_u32;257]; differing[0] = 2;
    next = 257;
    assert_eq!(compare_step(&left,&differing,&mut next,fresh.token()),Ok(None));
    assert_eq!(next,1);
    assert_eq!(compare_step(&left,&differing,&mut next,fresh.token()),Ok(Some(Ordering::Less)));
    assert_eq!(next,1);
}

#[test]
fn checked_read_precondition_failure_is_not_a_value() {
    let error = read_u32(&[7],1).unwrap_err();
    assert_eq!(error.code,ErrorCode::InternalInvariantViolation);
    assert_eq!(error.stage,None); assert_eq!(error.input_index,None);
    assert_eq!(read_u32(&[7],0),Ok(7));
    let mut next = 0;
    assert_eq!(compare_step(&[],&[],&mut next,CancellationToken::empty()),Ok(Some(Ordering::Equal)));
}
