//! 真实借位步骤及规范完成取消；失败现场不续跑、不消费半成品。

use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,Result};
use crate::{natural_from_canonical_limbs,natural_sub_capacity,sub_natural,sub_step::sub_step,sub_finish::finish_sub};

fn code<T>(result:Result<T>,expected:ErrorCode) {
    match result {Err(error)=>{assert_eq!(error.code,expected);assert_eq!(error.stage,None);assert_eq!(error.input_index,None);},Ok(_)=>panic!("预期错误却成功")}
}

#[test]
fn real_257_limb_borrow_step_cancels_without_progress_then_fresh_public_call_succeeds() {
    let mut left=[0_u32;257];left[256]=1;let right=[1];let state=CancellationState::new();
    let mut output=[0xa5a5_a5a5;257];let mut next=0;let mut borrow=0;let mut used=0;
    assert_eq!(sub_step(&left,&right,&mut output,&mut next,&mut borrow,&mut used,state.token()),Ok(false));
    assert_eq!((next,borrow,used),(256,1,256));assert!(output[..256].iter().all(|&x|x==u32::MAX));
    state.request_cancel();
    code(sub_step(&left,&right,&mut output,&mut next,&mut borrow,&mut used,state.token()),ErrorCode::Cancelled);
    assert_eq!((next,borrow,used),(256,1,256));assert_eq!(output[256],0xa5a5_a5a5);
    // 原失败现场终止；新state、output及完整公开入口独立核成功。
    let fresh=CancellationState::new();let mut successful=[0xdddd_dddd;257];
    let a=natural_from_canonical_limbs(&left,fresh.token()).unwrap();let b=natural_from_canonical_limbs(&right,fresh.token()).unwrap();
    let capacity=natural_sub_capacity(&a).unwrap();let value=sub_natural(&a,&b,&mut successful,&capacity,fresh.token()).unwrap();
    assert_eq!(value.limbs(),&[u32::MAX;256]);assert_eq!(value.bit_len(),8192);assert_eq!(successful[256],0);
}

#[test]
fn canonical_completion_observes_cancel_after_last_write() {
    let state=CancellationState::new();let mut output=[77;3];let mut next=0;let mut borrow=0;let mut used=0;
    assert_eq!(sub_step(&[0,0,1],&[1,u32::MAX],&mut output,&mut next,&mut borrow,&mut used,state.token()),Ok(true));
    assert_eq!((next,borrow,used),(3,0,1));assert_eq!(output,[u32::MAX,0,0]);state.request_cancel();
    code(finish_sub(&mut output,next,borrow,used,65,state.token()),ErrorCode::Cancelled);assert_eq!(output,[u32::MAX,0,0]);
}

#[test]
fn nonzero_final_borrow_or_invalid_used_cannot_issue_even_a_canonical_prefix() {
    let state=CancellationState::new();state.request_cancel();let mut output=[7];
    code(finish_sub(&mut output,1,1,1,32,state.token()),ErrorCode::InternalInvariantViolation);
    code(finish_sub(&mut output,1,0,2,32,state.token()),ErrorCode::InternalInvariantViolation);
    assert_eq!(output,[7]);
    code(finish_sub(&mut output,1,0,1,2,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);
}
