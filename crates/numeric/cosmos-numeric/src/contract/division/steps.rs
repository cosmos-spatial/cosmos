//! 真正257字步骤、规范used、借位β和有限私有前件判别。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,Result};
use crate::{natural_from_canonical_limbs as natural,div_rem_clear::{clear_div_step,clear_div_work},div_rem_shift::shift_div_remainder_step,div_rem_sub::sub_div_remainder_step,div_rem_compare::compare_div_remainder,div_rem_quotient::write_div_quotient_bit,div_rem_work::divide_work,div_rem_finish::finish_div_value,div_rem_remainder::advance_div_remainder};
fn code<T>(r:Result<T>,c:ErrorCode) {match r {Err(e)=>{assert_eq!(e.code,c);assert_eq!((e.stage,e.input_index),(None,None));},Ok(_)=>panic!("预期错误")}}
#[test]
fn actual_clear_shift_and_subtract_cross_the_256_word_boundary() {
    let t=CancellationToken::empty();let mut r=[u32::MAX;257];let mut next=0;assert!(!clear_div_step(&mut r,257,&mut next,t).unwrap());assert_eq!(next,256);assert_eq!(r[256],u32::MAX);assert!(clear_div_step(&mut r,257,&mut next,t).unwrap());assert_eq!(r,[0;257]);
    r[..256].fill(u32::MAX);let mut used=0;let mut carry=1;next=0;assert!(!shift_div_remainder_step(&mut r,257,&mut next,&mut carry,&mut used,t).unwrap());assert_eq!((next,carry,used),(256,1,256));assert!(shift_div_remainder_step(&mut r,257,&mut next,&mut carry,&mut used,t).unwrap());assert_eq!((next,carry,used),(257,0,257));assert_eq!(r[256],1);
    r.fill(0);r[256]=1;let divisor=[u32::MAX;256];next=0;used=0;let mut borrow=0;assert!(!sub_div_remainder_step(&divisor,&mut r,257,&mut next,&mut borrow,&mut used,t).unwrap());assert_eq!((next,borrow,used),(256,1,1));assert_eq!((r[0],r[256]),(1,1));assert!(sub_div_remainder_step(&divisor,&mut r,257,&mut next,&mut borrow,&mut used,t).unwrap());assert_eq!((next,borrow,used),(257,0,1));assert_eq!(r[0],1);assert!(r[1..].iter().all(|&x|x==0));
}
#[test]
fn canonical_prefix_quotient_positions_and_none_mode_have_distinct_semantics() {
    let t=CancellationToken::empty();assert_eq!(compare_div_remainder(&[1,0],1,&[2],t).unwrap(),Ordering::Less);
    let mut q=[0;2];let mut used=0;write_div_quotient_bit(&mut q,1,0,true,&mut used).unwrap();write_div_quotient_bit(&mut q,0,0,true,&mut used).unwrap();assert_eq!((q,used),([1,1],2));
    let u=natural(&[0,1],t).unwrap();let d=natural(&[1],t).unwrap();let mut r=[u32::MAX];let counts=divide_work(&u,&d,None,&mut r,1,t).unwrap();assert_eq!(counts,(0,0));assert_eq!(r,[0]);assert_eq!(u.limbs(),&[0,1]);
    let mut r=[0xffff_fffe,0];let mut used=1;assert!(advance_div_remainder(&[u32::MAX],&mut r,2,1,&mut used,t).unwrap());assert_eq!((r,used),([0xffff_fffe,0],1));
}
#[test]
fn cancellation_and_invalid_private_progress_never_finish_a_value() {
    let t=CancellationToken::empty();let mut r=[7];let mut next=0;let mut used=1;let mut carry=0;code(shift_div_remainder_step(&mut r,1,&mut next,&mut carry,&mut used,t),ErrorCode::InternalInvariantViolation);assert_eq!(r,[7]);
    used=0;carry=2;code(shift_div_remainder_step(&mut r,1,&mut next,&mut carry,&mut used,t),ErrorCode::InternalInvariantViolation);let mut borrow=2;code(sub_div_remainder_step(&[1],&mut r,1,&mut next,&mut borrow,&mut used,t),ErrorCode::InternalInvariantViolation);
    next=2;code(clear_div_step(&mut r,1,&mut next,t),ErrorCode::InternalInvariantViolation);code(write_div_quotient_bit(&mut r,0,32,true,&mut used),ErrorCode::InternalInvariantViolation);code(compare_div_remainder(&r,2,&[1],t),ErrorCode::InternalInvariantViolation);
    code(finish_div_value(&mut r,1,2,32,t),ErrorCode::InternalInvariantViolation);code(finish_div_value(&mut r,1,1,1,t),ErrorCode::InternalInvariantViolation);code(advance_div_remainder(&[1],&mut r,1,2,&mut used,t),ErrorCode::InternalInvariantViolation);
    let state=CancellationState::new();state.request_cancel();code(clear_div_work(&mut r,1,state.token()),ErrorCode::Cancelled);assert_eq!(r,[7]);code(finish_div_value(&mut r,1,1,32,state.token()),ErrorCode::Cancelled);
}

#[test]
fn maximum_word_divisor_matches_both_output_modes_and_preserves_dirty_tails() {
    let token = CancellationToken::empty();
    let dividend = natural(&[u32::MAX, u32::MAX - 1], token).unwrap();
    let divisor = natural(&[u32::MAX], token).unwrap();
    let mut quotient = [17; 3];
    let mut remainder = [19; 3];
    assert_eq!(
        divide_work(&dividend, &divisor, Some(&mut quotient), &mut remainder, 2, token).unwrap(),
        (1, 1),
    );
    assert_eq!(quotient, [u32::MAX, 0, 17]);
    assert_eq!(remainder, [u32::MAX - 1, 0, 19]);
    remainder.fill(19);
    assert_eq!(
        divide_work(&dividend, &divisor, None, &mut remainder, 2, token).unwrap(),
        (0, 1),
    );
    assert_eq!(remainder, [u32::MAX - 1, 0, 19]);
}
