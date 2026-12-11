//! 确定性驱动生产步进，验证段边界取消、完整初始化和重试。

use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_memory::{Bitmap, BufferLayout, Building, OwnedBuffer};
use crate::{Domain, check_permutation};
use super::check::permutation_step;

#[test]
fn step_256_cancel_preserves_cursor_and_retry_rebuilds() {
    let order = core::array::from_fn::<_,257,_>(|i| (256-i) as u64);
    let domain = Domain::<u8>::new(257);
    let mut inverse_owner = OwnedBuffer::<u64,Building>::try_allocate(BufferLayout::for_capacity(257).unwrap()).unwrap();
    let mut marks_owner = OwnedBuffer::<u8,Building>::try_allocate(BufferLayout::for_capacity(33).unwrap()).unwrap();
    let mut inverse = inverse_owner.loan();
    inverse.fill_to(257,0,CancellationToken::empty()).unwrap();
    let dirty = Bitmap::prepare(marks_owner.loan(),257).unwrap_or_else(|_| panic!("已给足位图容量"));
    let mut marks = dirty.reset(CancellationToken::empty()).unwrap_or_else(|_| panic!("未取消清零"));
    let state = CancellationState::new();
    let mut next = 0;
    assert!(!permutation_step(&order,257,&mut inverse,&mut marks,&mut next,state.token()).unwrap());
    assert_eq!(next,256);
    for j in 0..256 { assert_eq!(inverse.as_slice()[order[j] as usize],j as u64); }
    state.request_cancel();
    assert_eq!(permutation_step(&order,257,&mut inverse,&mut marks,&mut next,state.token()).unwrap_err().code,ErrorCode::Cancelled);
    assert_eq!(next,256);
    assert_eq!(inverse.len(),257);
    drop(marks);
    let view = check_permutation(&domain,&domain,&order,&mut inverse,marks_owner.loan(),CancellationToken::empty()).unwrap();
    for i in 0..257 { assert_eq!(view.to_new(domain.position(i).unwrap()).unwrap().index(),256-i); }
}

#[test]
fn completed_step_has_no_late_poll_and_rejected_step_does_not_advance() {
    let mut inverse_owner = OwnedBuffer::<u64,Building>::try_allocate(BufferLayout::for_capacity(3).unwrap()).unwrap();
    let mut marks_owner = OwnedBuffer::<u8,Building>::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
    let mut inverse = inverse_owner.loan();
    inverse.fill_to(3,0,CancellationToken::empty()).unwrap();
    let dirty = Bitmap::prepare(marks_owner.loan(),3).unwrap_or_else(|_| panic!("容量"));
    let mut marks = dirty.reset(CancellationToken::empty()).unwrap_or_else(|_| panic!("清零"));
    let mut next = 0;
    assert_eq!(permutation_step(&[0,1,1],3,&mut inverse,&mut marks,&mut next,CancellationToken::empty()).unwrap_err().code,ErrorCode::CandidateRejected);
    assert_eq!(next,2);
    assert_eq!(inverse.as_slice(),&[0,1,0]);
    drop(marks);
    let dirty = Bitmap::prepare(marks_owner.loan(),3).unwrap_or_else(|_| panic!("容量"));
    let mut marks = dirty.reset(CancellationToken::empty()).unwrap_or_else(|_| panic!("清零"));
    let state = CancellationState::new();
    next = 0;
    let finished = permutation_step(&[2,0,1],3,&mut inverse,&mut marks,&mut next,state.token()).unwrap();
    state.request_cancel();
    assert!(finished);
    assert_eq!(next,3);
    assert_eq!(inverse.as_slice(),&[1,2,0]);
}
