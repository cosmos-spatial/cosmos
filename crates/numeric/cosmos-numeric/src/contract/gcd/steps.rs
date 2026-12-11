//! 256/257字真复制、等容量轮转、零work和有限错误进度。
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,Result};
use crate::{natural_from_canonical_limbs as natural,NaturalCapacity,gcd_copy::{copy_gcd_step,copy_gcd_limbs},gcd_prefix::gcd_prefix,gcd_remainder::gcd_remainder,gcd_work::gcd_work};
fn code<T>(r:Result<T>,c:ErrorCode) {match r {Err(e)=>{assert_eq!(e.code,c);assert_eq!((e.stage,e.input_index),(None,None));},Ok(_)=>panic!("预期错误")}}
#[test]
fn actual_initial_and_final_copy_steps_cross_256_words_and_never_advance_on_error() {
    let t=CancellationToken::empty();let mut input=[0;257];input[256]=1;let mut output=[u32::MAX;258];let mut next=0;
    assert!(!copy_gcd_step(&input,&mut output,&mut next,t).unwrap());assert_eq!(next,256);assert_eq!(output[256],u32::MAX);assert!(output[..256].iter().all(|&w|w==0));
    assert!(copy_gcd_step(&input,&mut output,&mut next,t).unwrap());assert_eq!(next,257);assert_eq!((output[256],output[257]),(1,u32::MAX));
    let mut final_output=[u32::MAX;258];assert_eq!(copy_gcd_limbs(&input,&mut final_output,t).unwrap(),257);assert_eq!(final_output,output);
    let state=CancellationState::new();let mut output=[u32::MAX;257];next=0;assert!(!copy_gcd_step(&input,&mut output,&mut next,state.token()).unwrap());state.request_cancel();
    code(copy_gcd_step(&input,&mut output,&mut next,state.token()),ErrorCode::Cancelled);assert_eq!(next,256);assert_eq!(output[256],u32::MAX);
}
#[test]
fn real_none_remainder_rotation_and_zero_work_ignore_dirty_tails() {
    let t=CancellationToken::empty();let cap=NaturalCapacity::for_max_bits(33).unwrap();let a=natural(&[0xffff_fffd],t).unwrap();let b=natural(&[u32::MAX],t).unwrap();
    let mut x=[0xffff_fffd,u32::MAX];let mut y=[u32::MAX,u32::MAX];let mut r=[u32::MAX;2];
    assert_eq!(gcd_remainder(&a,&b,&mut r,&cap,t).unwrap(),1);assert_eq!(r,[0xffff_fffd,0]);
    let result=gcd_work(&mut x,&mut y,&mut r,1,1,32,&cap,t).unwrap();assert_eq!(result.limbs(),&[1]);
    let zero=natural(&[],t).unwrap();let mut dirty=[u32::MAX;2];assert_eq!(gcd_remainder(&zero,&b,&mut dirty,&cap,t).unwrap(),0);assert_eq!(dirty,[u32::MAX;2]);
    let mut x=[u32::MAX;2];let mut y=[u32::MAX;2];let mut r=[u32::MAX;2];assert_eq!(gcd_work(&mut x,&mut y,&mut r,0,0,1,&cap,t).unwrap().limbs(),&[]);
}
#[test]
fn invalid_progress_prefix_and_cancelled_empty_copy_do_not_finish_values() {
    let t=CancellationToken::empty();let mut out=[9];let mut next=2;code(copy_gcd_step(&[1],&mut out,&mut next,t),ErrorCode::InternalInvariantViolation);assert_eq!((next,out),(2,[9]));
    next=0;code(copy_gcd_step(&[1,2],&mut out,&mut next,t),ErrorCode::InternalInvariantViolation);assert_eq!((next,out),(0,[9]));
    code(gcd_prefix(&[1],2,32,t),ErrorCode::InternalInvariantViolation);code(gcd_prefix(&[8],1,3,t),ErrorCode::InternalInvariantViolation);
    let state=CancellationState::new();state.request_cancel();code(copy_gcd_step(&[],&mut out,&mut next,state.token()),ErrorCode::Cancelled);assert_eq!((next,out),(0,[9]));
    code(gcd_prefix(&[6],1,3,state.token()),ErrorCode::Cancelled);let cap=NaturalCapacity::for_max_bits(33).unwrap();let a=natural(&[1],t).unwrap();let zero=natural(&[],t).unwrap();let mut r=[9;2];code(gcd_remainder(&a,&zero,&mut r,&cap,t),ErrorCode::InternalInvariantViolation);assert_eq!(r,[9;2]);
}
