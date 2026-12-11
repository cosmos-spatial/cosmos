//! 新机器父的宽中间值、跨256段used和真实共同递推；旧依赖矩阵不重开。
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,Result};
use crate::{sqrt_rem_threshold::make_sqrt_threshold_step,sqrt_rem_shift::shift_sqrt_remainder_step,sqrt_rem_pair::advance_sqrt_pair};
fn code<T>(r:Result<T>,expected:ErrorCode) {match r {Err(e)=>{assert_eq!(e.code,expected);assert_eq!((e.stage,e.input_index),(None,None));},Ok(_)=>panic!("预期错误")}}
#[test]
fn threshold_and_fourfold_keep_u64_carry_and_used_across_257_words() {
    let mut root=[u32::MAX;257];root[256]=1;let mut c=[99;258];let (mut next,mut carry,mut used)=(0,1,0);
    assert!(!make_sqrt_threshold_step(&root,&mut c,257,&mut next,&mut carry,&mut used,CancellationToken::empty()).unwrap());assert_eq!((next,carry,used),(256,3,256));assert_eq!(c[0],u32::MAX-2);assert!(c[1..256].iter().all(|&w|w==u32::MAX));assert_eq!(c[256],99);
    assert!(make_sqrt_threshold_step(&root,&mut c,257,&mut next,&mut carry,&mut used,CancellationToken::empty()).unwrap());assert_eq!((next,carry,used),(257,0,257));assert_eq!((c[256],c[257]),(7,99));
    let mut r=[u32::MAX;258];r[0]=u32::MAX-1;r[256]=3;r[257]=88;let (mut next,mut carry,mut used)=(0,3,0);
    assert!(!shift_sqrt_remainder_step(&mut r,257,&mut next,&mut carry,&mut used,CancellationToken::empty()).unwrap());assert_eq!((next,carry,used),(256,3,256));assert_eq!(r[0],u32::MAX-4);
    assert!(shift_sqrt_remainder_step(&mut r,257,&mut next,&mut carry,&mut used,CancellationToken::empty()).unwrap());assert_eq!((next,carry,used),(257,0,257));assert_eq!((r[256],r[257]),(15,88));
}
#[test]
fn actual_two_pair_progress_uses_old_root_and_jointly_updates_remainder() {
    let mut s=[0];let mut r=[0];let mut c=[99];let (mut su,mut ru)=(0,0);
    advance_sqrt_pair(&mut s,&mut r,&mut c,1,1,1,3,&mut su,&mut ru,CancellationToken::empty()).unwrap();assert_eq!((s,r,c,su,ru),([1],[2],[1],1,1));
    advance_sqrt_pair(&mut s,&mut r,&mut c,1,1,1,3,&mut su,&mut ru,CancellationToken::empty()).unwrap();assert_eq!((s,r,c,su,ru),([3],[6],[5],1,1));assert_eq!(s[0]*s[0]+r[0],15);
}
#[test]
fn illegal_machine_progress_is_iiv_and_pre_cancel_preserves_all_progress() {
    for (work,next0,used0,carry0) in [(2,0,0,1),(1,2,0,1),(1,0,1,1),(1,0,0,4)] {let mut c=[9];let (mut next,mut carry,mut used)=(next0,carry0,used0);code(make_sqrt_threshold_step(&[],&mut c,work,&mut next,&mut carry,&mut used,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);assert_eq!((c,next,carry,used),([9],next0,carry0,used0));let mut r=[10];code(shift_sqrt_remainder_step(&mut r,work,&mut next,&mut carry,&mut used,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);assert_eq!((r,next,carry,used),([10],next0,carry0,used0));}
    let mut c=[9];let (mut next,mut carry,mut used)=(0,1,0);code(make_sqrt_threshold_step(&[1,1],&mut c,1,&mut next,&mut carry,&mut used,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);assert_eq!(c,[9]);
    let state=CancellationState::new();state.request_cancel();code(make_sqrt_threshold_step(&[],&mut c,2,&mut next,&mut carry,&mut used,state.token()),ErrorCode::Cancelled);assert_eq!((c,next,carry,used),([9],0,1,0));
    let mut s=[0];let mut r=[0];let (mut su,mut ru)=(0,0);code(advance_sqrt_pair(&mut s,&mut r,&mut c,1,1,1,4,&mut su,&mut ru,CancellationToken::empty()),ErrorCode::InternalInvariantViolation);assert_eq!((s,r,c,su,ru),([0],[0],[9],0,0));
}
