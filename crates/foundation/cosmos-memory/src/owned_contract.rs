use core::mem::{align_of, forget, size_of};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, Result};
use crate::{BufferElement, BufferLayout, Building, Frozen, LoanBuffer, OwnedBuffer, prefix, raw};

fn error<T>(result: Result<T>, code: ErrorCode) {
    match result {
        Ok(_) => panic!("预期错误{code:?}"),
        Err(error) => { assert_eq!(error.code, code); assert_eq!(error.stage, None); assert_eq!(error.input_index, None); }
    }
}

fn real_pair<T: BufferElement + PartialEq + core::fmt::Debug>(first: T, second: T) {
    let before = raw::counts();
    {
        let layout = BufferLayout::<T>::for_capacity(3).unwrap();
        let mut a = OwnedBuffer::try_allocate(layout).unwrap();
        let mut b = OwnedBuffer::try_allocate(layout).unwrap();
        assert_eq!(raw::counts(), (before.0 + 2, before.1));
        assert_eq!(a.len(), 0);
        assert_eq!(a.capacity(), 3);
        assert_eq!(a.allocation_bytes(), (3 * size_of::<T>()) as u64);
        a.loan().fill_to(3, first, CancellationToken::empty()).unwrap();
        b.loan().fill_to(2, second, CancellationToken::empty()).unwrap();
        assert_eq!(a.as_slice(), &[first; 3]);
        assert_eq!(b.as_slice(), &[second; 2]);
        assert_eq!(a.as_slice().as_ptr() as usize % align_of::<T>(), 0);
        a.loan().as_mut_slice()[0] = second;
        assert_eq!(b.as_slice(), &[second; 2]);
        assert_eq!(a.read(0).unwrap(), second);
    }
    assert_eq!(raw::counts(), (before.0 + 2, before.1 + 2));
}

#[test]
fn fixed_system_real_pairs_cover_three_element_types() {
    real_pair(7_u8, 9_u8);
    real_pair(17_u32, u32::MAX);
    real_pair(23_u64, u64::MAX);
}

#[test]
fn zero_and_rejected_layouts_never_call_system() {
    let before = raw::counts();
    {
        let layout = BufferLayout::<u64>::for_capacity(0).unwrap();
        let mut owner = OwnedBuffer::try_allocate(layout).unwrap();
        assert_eq!(owner.capacity(), 0);
        assert_eq!(owner.allocation_bytes(), 0);
        assert!(owner.as_slice().is_empty());
        error(owner.loan().append(1), ErrorCode::RepresentationCapacityExceeded);
        owner.loan().fill_to(0, 1, CancellationToken::empty()).unwrap();
        assert!(owner.freeze(0).is_ok());
    }
    error(BufferLayout::<u8>::for_capacity(u64::MAX), ErrorCode::RepresentationCapacityExceeded);
    error(BufferLayout::<u32>::for_capacity(u64::MAX), ErrorCode::RepresentationCapacityExceeded);
    error(BufferLayout::<u64>::for_capacity(u64::MAX), ErrorCode::RepresentationCapacityExceeded);
    let max = (isize::MAX as u64) / size_of::<u64>() as u64;
    let layout = BufferLayout::<u64>::for_capacity(max).unwrap();
    assert_eq!(layout.capacity() as u64, max);
    assert_eq!(layout.allocation_bytes(), max * size_of::<u64>() as u64);
    error(BufferLayout::<u64>::for_capacity(max + 1), ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(raw::counts(), before);
}

#[test]
fn null_uses_the_production_result_branch_without_owner() {
    let before = raw::counts();
    error(raw::null_result(BufferLayout::<u32>::for_capacity(2).unwrap()), ErrorCode::AllocationFailed);
    assert_eq!(raw::counts(), before);
}

#[test]
fn forgotten_loan_preserves_owner_initialized_prefix() {
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::<u32>::for_capacity(4).unwrap()).unwrap();
    let mut loan = owner.loan();
    assert!(loan.is_empty());
    assert_eq!(loan.capacity(), 4);
    loan.append(37).unwrap();
    assert_eq!(loan.len(), 1);
    assert_eq!(loan.read(0).unwrap(), 37);
    forget(loan);
    assert_eq!(owner.len(), 1);
    assert_eq!(owner.read(0).unwrap(), 37);
    let left = owner.as_slice();
    let right = owner.as_slice();
    assert_eq!(left, right);
    error(owner.read(1), ErrorCode::InternalInvariantViolation);
}

#[test]
fn truncate_and_freeze_keep_same_allocation_and_return_builder() {
    let before = raw::counts();
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::<u64>::for_capacity(4).unwrap()).unwrap();
    owner.loan().fill_to(4, 8, CancellationToken::empty()).unwrap();
    owner.loan().truncate(1).unwrap();
    assert_eq!(owner.capacity(), 4);
    assert_eq!(owner.allocation_bytes(), 32);
    error(owner.read(1), ErrorCode::InternalInvariantViolation);
    error(owner.loan().truncate(2), ErrorCode::InternalInvariantViolation);
    let mut owner = match owner.freeze(2) {
        Err((failure, owner)) => { error::<()>(Err(failure), ErrorCode::InternalInvariantViolation); owner }
        Ok(_) => panic!("不匹配长度不得封存"),
    };
    owner.loan().append(9).unwrap();
    let frozen = match owner.freeze(2) { Ok(value) => value, Err(_) => panic!("应完整封存") };
    assert_eq!(frozen.as_slice(), &[8, 9]);
    assert_eq!(frozen.capacity(), 4);
    assert_eq!(raw::counts(), (before.0 + 1, before.1));
    drop(frozen);
    assert_eq!(raw::counts(), (before.0 + 1, before.1 + 1));
}

#[test]
fn shared_step_cancellation_and_loan_preserve_exact_prefix() {
    let state = CancellationState::new();
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::<u64>::for_capacity(600).unwrap()).unwrap();
    owner.loan().append(99).unwrap();
    prefix::fill_step(owner.raw.storage_mut(), &mut owner.initialized, 600, 7, state.token()).unwrap();
    assert_eq!(owner.len(), 257);
    state.request_cancel();
    for target in [0, 257, 600, usize::MAX] {
        error(owner.loan().fill_to(target, 8, state.token()), ErrorCode::Cancelled);
        assert_eq!(owner.len(), 257);
    }
    assert_eq!(owner.read(0).unwrap(), 99);
    assert!(owner.as_slice()[1..].iter().all(|&value| value == 7));
    owner.loan().fill_to(600, 8, CancellationToken::empty()).unwrap();
    assert!(owner.as_slice()[257..].iter().all(|&value| value == 8));
    error(owner.loan().fill_to(601, 8, CancellationToken::empty()), ErrorCode::RepresentationCapacityExceeded);
    error(owner.loan().fill_to(599, 8, CancellationToken::empty()), ErrorCode::InternalInvariantViolation);
}

#[test]
fn observe_actual_memory_control_layouts() {
    fn show<T>(name: &str) { std::println!("{name}: size={} align={}", size_of::<T>(), align_of::<T>()); }
    show::<BufferLayout<u32>>("BufferLayout<u32>");
    show::<OwnedBuffer<u32, Building>>("OwnedBuffer<u32,Building>");
    show::<OwnedBuffer<u32, Frozen>>("OwnedBuffer<u32,Frozen>");
    show::<LoanBuffer<'_, u32>>("LoanBuffer<u32>");
    show::<core::alloc::Layout>("Layout规划值");
    show::<cosmos_foundation::StorageExtent>("StorageExtent规划值");
    std::println!("RawAllocation<u32>: size={} align={}", raw::owned_allocation_control_size::<u32>(), raw::owned_allocation_control_alignment::<u32>());
}
