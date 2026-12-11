//! 真实有界步骤、完成取消与私有不变量失配；不复制算术循环。

use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,Result};
use crate::{natural_from_canonical_limbs,natural_add_capacity,add_natural,add_step::add_step,add_finish::finish_add};

fn code<T>(result:Result<T>,expected:ErrorCode) {
    match result {Err(error)=>{assert_eq!(error.code,expected);assert_eq!(error.stage,None);assert_eq!(error.input_index,None);},Ok(_)=>panic!("预期错误却成功")}
}

#[test]
fn real_257_limb_step_cancels_without_progress_or_success_view() {
    let left=[u32::MAX;257];let right=[1];let state=CancellationState::new();
    let mut output=[0xa5a5_a5a5;258];let mut next=0;let mut carry=0;let mut used=0;
    assert_eq!(add_step(&left,&right,&mut output,&mut next,&mut carry,&mut used,state.token()),Ok(false));
    assert_eq!((next,carry,used),(256,1,0));assert!(output[..256].iter().all(|&x|x==0));
    state.request_cancel();
    code(add_step(&left,&right,&mut output,&mut next,&mut carry,&mut used,state.token()),ErrorCode::Cancelled);
    assert_eq!((next,carry,used),(256,1,0));assert_eq!(output[256..],[0xa5a5_a5a5;2]);
    // 失败现场到此终止；成功计算使用全新状态、输出及完整入口。
    let fresh=CancellationState::new();let mut successful=[0xdddd_dddd;258];
    let a=natural_from_canonical_limbs(&left,fresh.token()).unwrap();let b=natural_from_canonical_limbs(&right,fresh.token()).unwrap();
    let cap=natural_add_capacity(&a,&b).unwrap();let value=add_natural(&a,&b,&mut successful,&cap,fresh.token()).unwrap();
    assert_eq!(value.limbs().len(),258);assert!(value.limbs()[..257].iter().all(|&x|x==0));assert_eq!(value.limbs()[257],1);assert_eq!(value.bit_len(),8225);
}

#[test]
fn canonical_completion_observes_cancel_after_last_arithmetic_write() {
    let state=CancellationState::new();let mut output=[77;2];let mut next=0;let mut carry=0;let mut used=0;
    assert_eq!(add_step(&[u32::MAX],&[1],&mut output,&mut next,&mut carry,&mut used,state.token()),Ok(true));
    assert_eq!((next,carry,used),(1,1,0));state.request_cancel();
    code(finish_add(&mut output,next,carry,used,33,state.token()),ErrorCode::Cancelled);
    assert_eq!(output,[0,1]);
}

#[test]
fn checked_private_step_and_finish_failures_do_not_invent_zero() {
    let mut output=[55];let mut next=2;let mut carry=0;let mut used=0;
    code(add_step(&[1],&[],&mut output,&mut next,&mut carry,&mut used,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);
    next=0;used=1;
    code(add_step(&[1],&[],&mut output,&mut next,&mut carry,&mut used,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);
    used=0;carry=2;
    code(add_step(&[1],&[],&mut output,&mut next,&mut carry,&mut used,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);assert_eq!(output,[55]);
    carry=0;
    code(add_step(&[1],&[],&mut [],&mut next,&mut carry,&mut used,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);assert_eq!((next,carry,used),(0,0,0));
    code(finish_add(&mut [],1,1,0,33,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);
    let mut two=[0,1];code(finish_add(&mut two,2,0,2,32,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);
    code(finish_add(&mut two,2,0,3,96,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);
}
