use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,Result};
use cosmos_index::{U64KeySource,group_offsets,prefix_offsets,stable_sort};
use cosmos_memory::{BufferLayout,OwnedBuffer};

fn fails<T>(result: Result<T>, code: ErrorCode) {
    match result { Err(error) => { assert_eq!(error.code,code); assert_eq!(error.stage,None); assert_eq!(error.input_index,None); }, Ok(_) => panic!("必须失败") }
}

#[test]
fn group_worst_case_capacity_preflight_preserves_prefix_and_cancel_has_priority() {
    let source = U64KeySource::<u8>::new(&[1,1,2]).unwrap();
    let layout = BufferLayout::for_capacity(3).unwrap();
    let mut p_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut q_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut out_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut p = p_owner.loan(); let mut q = q_owner.loan(); let mut out = out_owner.loan();
    let sorted = stable_sort(&source,&mut p,&mut q,CancellationToken::empty()).unwrap();
    out.append(77).unwrap(); out.append(88).unwrap();
    // 实际仅三边界也不能绕过n+1的预备容量合同。
    fails(group_offsets(&sorted,&mut out,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(out.as_slice(),&[77,88]);
    let state = CancellationState::new(); state.request_cancel();
    fails(group_offsets(&sorted,&mut out,state.token()),ErrorCode::Cancelled);
    assert_eq!(out.as_slice(),&[77,88]);
    let mut enough = OwnedBuffer::try_allocate(BufferLayout::for_capacity(4).unwrap()).unwrap();
    let mut enough = enough.loan(); enough.append(99).unwrap();
    fails(group_offsets(&sorted,&mut enough,state.token()),ErrorCode::Cancelled);
    assert_eq!(enough.as_slice(),&[99]);
    assert_eq!(group_offsets(&sorted,&mut enough,CancellationToken::empty()).unwrap(),&[0,2,3]);
}

#[test]
fn empty_scan_still_requires_one_slot_and_observes_entry_cancel_first() {
    let source = U64KeySource::<u8>::new(&[]).unwrap();
    let layout = BufferLayout::for_capacity(0).unwrap();
    let mut p_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut q_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut out_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut p = p_owner.loan(); let mut q = q_owner.loan(); let mut out = out_owner.loan();
    let sorted = stable_sort(&source,&mut p,&mut q,CancellationToken::empty()).unwrap();
    let state = CancellationState::new(); state.request_cancel();
    fails(group_offsets(&sorted,&mut out,state.token()),ErrorCode::Cancelled);
    fails(group_offsets(&sorted,&mut out,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);
    fails(prefix_offsets(&[],&mut out,state.token()),ErrorCode::Cancelled);
    fails(prefix_offsets(&[],&mut out,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);
    assert!(out.is_empty());
    let mut enough = OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
    let mut enough = enough.loan(); enough.append(99).unwrap();
    fails(prefix_offsets(&[],&mut enough,state.token()),ErrorCode::Cancelled);
    assert_eq!(enough.as_slice(),&[99]);
    assert_eq!(prefix_offsets(&[],&mut enough,CancellationToken::empty()).unwrap(),&[0]);
    assert_eq!(group_offsets(&sorted,&mut enough,CancellationToken::empty()).unwrap(),&[0]);
}
