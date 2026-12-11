//! 确定性驱动真实生产step，覆盖256/257边界、同域与私有前件。

use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_memory::{BufferLayout, OwnedBuffer};
use crate::{Domain, U64KeySource, migrate_u64_property};
use super::step::migrate_step;

#[test]
fn migration_step_256_of_257_cancel_preserves_prefix_and_retry() {
    let values = core::array::from_fn::<_,257,_>(|i| (i as u64)*17);
    let order = core::array::from_fn::<_,257,_>(|i| (256-i) as u64);
    let source = U64KeySource::<u8>::new(&values).unwrap(); let property = source.scalar_property();
    let new = Domain::new(257); let layout = BufferLayout::for_capacity(257).unwrap();
    let mut inverse_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut marks_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(33).unwrap()).unwrap();
    let mut target_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut inverse = inverse_owner.loan(); let mut output = target_owner.loan();
    let map = property.permutation(&new,&order,&mut inverse,marks_owner.loan(),CancellationToken::empty()).unwrap();
    let state = CancellationState::new();
    assert!(!migrate_step(&property,&new,&map,257,&mut output,state.token()).unwrap());
    assert_eq!(output.len(),256);
    for j in 0..256 { assert_eq!(output.as_slice()[j],values[256-j]); }
    state.request_cancel();
    assert_eq!(migrate_step(&property,&new,&map,257,&mut output,state.token()).unwrap_err().code,ErrorCode::Cancelled);
    assert_eq!(output.len(),256);
    let target = migrate_u64_property(&property,&new,&map,&mut output,CancellationToken::empty()).unwrap();
    for j in 0..257 { assert_eq!(target.read(new.position(j).unwrap()).unwrap(),values[(256-j) as usize]); }
}

#[test]
fn completed_256_has_no_late_poll_and_invalid_cursor_is_iiv() {
    let values = [u64::MAX;256]; let order = core::array::from_fn::<_,256,_>(|i| i as u64);
    let source = U64KeySource::<u8>::new(&values).unwrap(); let property = source.scalar_property();
    let new = Domain::new(256); let layout = BufferLayout::for_capacity(257).unwrap();
    let mut inverse_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut marks_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(32).unwrap()).unwrap();
    let mut target_owner = OwnedBuffer::try_allocate(layout).unwrap();
    let mut inverse = inverse_owner.loan(); let mut output = target_owner.loan();
    let map = property.permutation(&new,&order,&mut inverse,marks_owner.loan(),CancellationToken::empty()).unwrap();
    let state = CancellationState::new();
    let finished = migrate_step(&property,&new,&map,256,&mut output,state.token()).unwrap();
    state.request_cancel(); assert!(finished); assert_eq!(output.len(),256);
    output.append(9).unwrap();
    assert_eq!(migrate_step(&property,&new,&map,256,&mut output,CancellationToken::empty()).unwrap_err().code,ErrorCode::InternalInvariantViolation);
    assert_eq!(output.len(),257);
}

#[test]
fn new_migration_rejects_same_domain_while_existing_permutation_accepts_it() {
    for n in [0_u64,1] {
        let source = U64KeySource::<u8>::new(&[7][..n as usize]).unwrap();
        let property = source.scalar_property(); let domain = source.domain();
        let mut inverse_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(n).unwrap()).unwrap();
        let mut marks_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
        let mut target_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
        let mut inverse = inverse_owner.loan(); let mut output = target_owner.loan(); output.append(99).unwrap();
        let map = property.permutation(domain,&[0][..n as usize],&mut inverse,marks_owner.loan(),CancellationToken::empty()).unwrap();
        assert_eq!(map.len(),n);
        assert_eq!(migrate_u64_property(&property,domain,&map,&mut output,CancellationToken::empty()).err().unwrap().code,ErrorCode::ContractMismatch);
        assert_eq!(output.as_slice(),&[99]);
    }
}
