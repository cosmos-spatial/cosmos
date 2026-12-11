//! 直接驱动生产共用步进，在确定的步骤边界请求取消，不依赖sleep或竞态。

extern crate std;

use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_memory::{BufferLayout, OwnedBuffer};
use crate::{U64KeySource, group_offsets, prefix_offsets, stable_sort};
use crate::group_offsets::group_step;
use crate::merge_cursor::MergeCursor;
use crate::prefix_offsets::prefix_step;
use crate::stable_sort::{identity_step, merge_chunk};

#[test]
fn identity_and_partial_merge_cancel_keep_exact_prefix_then_retry() {
    let keys = [5; 512];
    let source = U64KeySource::<u8>::new(&keys).unwrap();
    let layout = BufferLayout::for_capacity(512).unwrap();
    let mut p_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut q_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut p = p_owner.loan(); let mut q = q_owner.loan();
    let state = CancellationState::new();
    assert!(!identity_step(&mut p,512,state.token()).unwrap());
    assert_eq!(p.len(),256);
    state.request_cancel();
    assert_eq!(identity_step(&mut p,512,state.token()).unwrap_err().code,ErrorCode::Cancelled);
    assert!(p.as_slice().iter().enumerate().all(|(i,&v)| v == i as u64));
    assert!(identity_step(&mut p,512,CancellationToken::empty()).unwrap());
    let state = CancellationState::new();
    let mut cursor = MergeCursor { left:0,left_end:256,right:256,right_end:512 };
    assert!(!merge_chunk(&source,p.as_slice(),&mut q,&mut cursor,state.token()).unwrap());
    assert_eq!(q.len(),256);
    state.request_cancel();
    assert_eq!(merge_chunk(&source,p.as_slice(),&mut q,&mut cursor,state.token()).unwrap_err().code,ErrorCode::Cancelled);
    assert_eq!(q.len(),256);
    assert!(q.as_slice().iter().enumerate().all(|(i,&v)| v == i as u64));
    let sorted = stable_sort(&source,&mut p,&mut q,CancellationToken::empty()).unwrap();
    for i in 0..512 { assert_eq!(sorted.source_at(i).unwrap().index(),i); }
    assert_eq!(keys,[5;512]);
}

#[test]
fn group_and_prefix_steps_cancel_keep_prefix_retry_and_no_late_poll() {
    let keys = core::array::from_fn::<_,514,_>(|i| i as u64);
    let source = U64KeySource::<u8>::new(&keys).unwrap();
    let mut p_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(514).unwrap()).unwrap();
    let mut q_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(514).unwrap()).unwrap();
    let mut scan_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(515).unwrap()).unwrap();
    let mut p = p_owner.loan(); let mut q = q_owner.loan(); let mut out = scan_owner.loan();
    let sorted = stable_sort(&source,&mut p,&mut q,CancellationToken::empty()).unwrap();
    let state = CancellationState::new();
    out.append(0).unwrap();
    let mut next = 1;
    assert!(!group_step(&sorted,&mut out,&mut next,state.token()).unwrap());
    assert_eq!(next,257); assert_eq!(out.len(),257);
    state.request_cancel();
    assert_eq!(group_step(&sorted,&mut out,&mut next,state.token()).unwrap_err().code,ErrorCode::Cancelled);
    assert!(out.as_slice().iter().enumerate().all(|(i,&v)| v == i as u64));
    assert_eq!(group_offsets(&sorted,&mut out,CancellationToken::empty()).unwrap().len(),515);
    out.truncate(0).unwrap(); out.append(0).unwrap();
    let lengths = [1;513];
    let state = CancellationState::new();
    assert!(!prefix_step(&lengths,&mut out,state.token()).unwrap());
    assert_eq!(out.len(),257);
    state.request_cancel();
    assert_eq!(prefix_step(&lengths,&mut out,state.token()).unwrap_err().code,ErrorCode::Cancelled);
    assert!(out.as_slice().iter().enumerate().all(|(i,&v)| v == i as u64));
    assert_eq!(prefix_offsets(&lengths,&mut out,CancellationToken::empty()).unwrap().last(),Some(&513));
    out.truncate(0).unwrap(); out.append(0).unwrap();
    let state = CancellationState::new();
    let completed = prefix_step(&[2,0,3],&mut out,state.token()).unwrap();
    state.request_cancel();
    assert!(completed); assert_eq!(out.as_slice(),&[0,2,2,5]);
}
