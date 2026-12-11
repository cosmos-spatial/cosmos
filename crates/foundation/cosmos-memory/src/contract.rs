extern crate std;

use core::mem::MaybeUninit;
#[cfg(debug_assertions)]
use core::mem::size_of;

use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, Result};

use crate::{Buffer, BufferElement, Building, Frozen};

fn assert_error<T>(result: Result<T>, code: ErrorCode) {
    match result {
        Ok(_) => panic!("预期错误 {code:?}，实际成功"),
        Err(error) => {
            assert_eq!(error.code, code);
            assert_eq!(error.stage, None);
            assert_eq!(error.input_index, None);
        }
    }
}

fn freeze_exact<'a, T: BufferElement>(buffer: Buffer<'a, T, Building>, len: usize) -> Buffer<'a, T, Frozen> {
    match buffer.freeze(len) {
        Ok(frozen) => frozen,
        Err((error, _)) => panic!("预期封存成功，实际 {error:?}"),
    }
}

#[test]
fn new_buffer_has_empty_initialized_prefix() {
    let mut storage = [MaybeUninit::<u32>::uninit(); 3];
    let buffer = Buffer::new(&mut storage);
    assert_eq!(buffer.len(), 0);
    assert_eq!(buffer.capacity(), 3);
    assert!(buffer.is_empty());
    assert_eq!(buffer.as_slice(), &[]);
    assert_error(buffer.read(0), ErrorCode::InternalInvariantViolation);
    assert_error(buffer.read(usize::MAX), ErrorCode::InternalInvariantViolation);
    #[cfg(debug_assertions)]
    std::println!("本机布局（不作ABI承诺）：Building={} Frozen={} Buffer<u8>={} Buffer<u32>={} Buffer<u64>={} CancellationState={} CancellationToken={}",
        size_of::<Building>(), size_of::<Frozen>(), size_of::<Buffer<'_, u8, Building>>(),
        size_of::<Buffer<'_, u32, Building>>(), size_of::<Buffer<'_, u64, Building>>(),
        size_of::<CancellationState>(), size_of::<CancellationToken<'_>>());
}

fn element_domain_smoke<T: BufferElement + PartialEq + core::fmt::Debug>(value: T) {
    let mut storage = [MaybeUninit::<T>::uninit(); 1];
    let mut buffer = Buffer::new(&mut storage);
    buffer.append(value).unwrap();
    assert_eq!(buffer.read(0).unwrap(), value);
    assert_error(buffer.append(value), ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(freeze_exact(buffer, 1).as_slice(), &[value]);
}

#[test]
fn zero_capacity_and_closed_element_domain() {
    let mut storage = [];
    let mut buffer = Buffer::<u8, Building>::new(&mut storage);
    assert_eq!(buffer.capacity(), 0);
    assert_error(buffer.append(1), ErrorCode::RepresentationCapacityExceeded);
    assert_error(buffer.read(0), ErrorCode::InternalInvariantViolation);
    buffer.truncate(0).unwrap();
    buffer.fill_to(0, 9, CancellationToken::empty()).unwrap();
    assert_error(buffer.fill_to(1, 9, CancellationToken::empty()), ErrorCode::RepresentationCapacityExceeded);
    assert!(freeze_exact(buffer, 0).as_slice().is_empty());
    element_domain_smoke(255_u8);
    element_domain_smoke(u32::MAX);
    element_domain_smoke(u64::MAX);
}

#[test]
fn append_boundaries_reject_tail_and_preserve_full_value() {
    let mut storage = [MaybeUninit::<u64>::uninit(); 3];
    let mut buffer = Buffer::new(&mut storage);
    buffer.append(11).unwrap();
    assert_eq!(buffer.read(0).unwrap(), 11);
    assert_error(buffer.read(1), ErrorCode::InternalInvariantViolation);
    buffer.append(22).unwrap();
    buffer.append(u64::MAX).unwrap();
    assert_eq!(buffer.read(2).unwrap(), u64::MAX);
    assert_error(buffer.append(44), ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(buffer.as_slice(), &[11, 22, u64::MAX]);
    assert_eq!(buffer.len(), buffer.capacity());
    assert_error(buffer.read(3), ErrorCode::InternalInvariantViolation);
}

#[test]
fn truncate_and_refill_rewrite_stale_tail() {
    let mut storage = [MaybeUninit::<u32>::uninit(); 4];
    let mut buffer = Buffer::new(&mut storage);
    for value in [1, 2, 3, 4] {
        buffer.append(value).unwrap();
    }
    buffer.truncate(2).unwrap();
    assert_error(buffer.read(2), ErrorCode::InternalInvariantViolation);
    assert_error(buffer.truncate(3), ErrorCode::InternalInvariantViolation);
    assert_eq!(buffer.as_slice(), &[1, 2]);
    assert_error(buffer.fill_to(1, 8, CancellationToken::empty()), ErrorCode::InternalInvariantViolation);
    buffer.fill_to(4, 9, CancellationToken::empty()).unwrap();
    assert_eq!(buffer.as_slice(), &[1, 2, 9, 9]);
    buffer.truncate(4).unwrap();
    buffer.truncate(0).unwrap();
    assert!(buffer.is_empty());
    assert_eq!(buffer.capacity(), 4);
    buffer.fill_to(4, 7, CancellationToken::empty()).unwrap();
    assert_eq!(buffer.as_slice(), &[7; 4]);
}

#[test]
fn standard_checked_ranges_and_exclusive_splits() {
    let mut storage = [MaybeUninit::<u8>::uninit(); 5];
    let mut buffer = Buffer::new(&mut storage);
    buffer.fill_to(4, 1, CancellationToken::empty()).unwrap();
    let view = buffer.as_slice();
    assert_eq!(view.get(1..3), Some(&[1, 1][..]));
    assert_eq!(view.get(3..5), None);
    assert_eq!(view.get(4..4), Some(&[][..]));
    assert_eq!(view.split_at_checked(0), Some((&[][..], &[1; 4][..])));
    assert_eq!(view.split_at_checked(4), Some((&[1; 4][..], &[][..])));
    assert_eq!(view.split_at_checked(5), None);
    {
        let (left, right) = buffer.as_mut_slice().split_at_mut_checked(2).unwrap();
        left[0] = 2;
        right[0] = 3;
        assert_eq!(left, &[2, 1]);
        assert_eq!(right, &[3, 1]);
    }
    assert!(buffer.as_mut_slice().split_at_mut_checked(5).is_none());
    let (left, right) = buffer.as_mut_slice().split_at_mut_checked(0).unwrap();
    assert!(left.is_empty());
    right[3] = 4;
    let (left, right) = buffer.as_mut_slice().split_at_mut_checked(4).unwrap();
    assert_eq!(left, &[2, 1, 3, 4]);
    assert!(right.is_empty());
    assert_eq!(buffer.len(), 4);
    assert_eq!(buffer.as_slice(), &[2, 1, 3, 4]);
}

#[test]
fn failed_freeze_returns_complete_builder_then_success() {
    let mut storage = [MaybeUninit::<u32>::uninit(); 4];
    let mut buffer = Buffer::new(&mut storage);
    buffer.append(10).unwrap();
    buffer.append(20).unwrap();
    let mut returned = match buffer.freeze(3) {
        Ok(_) => panic!("长度不匹配不应封存成功"),
        Err((error, returned)) => {
            assert_error::<()>(Err(error), ErrorCode::InternalInvariantViolation);
            returned
        }
    };
    assert_eq!(returned.as_slice(), &[10, 20]);
    assert_eq!(returned.capacity(), 4);
    returned.append(30).unwrap();
    let frozen = freeze_exact(returned, 3);
    assert_eq!(frozen.len(), 3);
    assert_eq!(frozen.capacity(), 4);
    assert!(!frozen.is_empty());
    assert_eq!(frozen.as_slice(), &[10, 20, 30]);
    assert_error(frozen.read(3), ErrorCode::InternalInvariantViolation);
}

#[test]
fn native_move_swap_partial_end_and_forget_allow_legal_reborrow() {
    let mut first_storage = [MaybeUninit::<u8>::uninit(); 3];
    let mut second_storage = [MaybeUninit::<u8>::uninit(); 1];
    {
        let mut original = Buffer::new(&mut first_storage);
        original.append(7).unwrap();
        let mut moved = original;
        assert_eq!(moved.as_slice(), &[7]);
        let mut second = Buffer::new(&mut second_storage);
        second.append(9).unwrap();
        core::mem::swap(&mut moved, &mut second);
        assert_eq!(moved.capacity(), 1);
        assert_eq!(moved.as_slice(), &[9]);
        assert_eq!(second.capacity(), 3);
        assert_eq!(second.as_slice(), &[7]);
    }
    let mut fresh = Buffer::new(&mut first_storage);
    assert_eq!(fresh.len(), 0);
    fresh.append(8).unwrap();
    core::mem::forget(fresh);
    let mut after_forget = Buffer::new(&mut first_storage);
    assert_eq!(after_forget.len(), 0);
    assert_error(after_forget.read(0), ErrorCode::InternalInvariantViolation);
    after_forget.append(6).unwrap();
    let frozen = freeze_exact(after_forget, 1);
    assert_eq!(frozen.as_slice(), &[6]);
    core::mem::forget(frozen);
    assert!(Buffer::new(&mut first_storage).is_empty());
}

#[test]
fn fill_crosses_256_boundary_and_preserves_old_prefix() {
    let mut storage = [MaybeUninit::<u32>::uninit(); 520];
    let mut buffer = Buffer::new(&mut storage);
    buffer.append(17).unwrap();
    buffer.fill_to(257, 3, CancellationToken::empty()).unwrap();
    assert_eq!(buffer.len(), 257);
    assert_eq!(buffer.read(0).unwrap(), 17);
    assert!(buffer.as_slice()[1..].iter().all(|&value| value == 3));
    buffer.fill_to(520, 4, CancellationToken::empty()).unwrap();
    assert!(buffer.as_slice()[257..].iter().all(|&value| value == 4));
    assert_error(buffer.fill_to(521, 9, CancellationToken::empty()), ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(buffer.len(), 520);
    assert_eq!(buffer.read(519).unwrap(), 4);
}

#[test]
fn entry_cancellation_wins_even_for_no_work_and_invalid_target() {
    let state = CancellationState::new();
    let mut storage = [MaybeUninit::<u8>::uninit(); 2];
    let mut buffer = Buffer::new(&mut storage);
    buffer.append(5).unwrap();
    state.request_cancel();
    for target in [0, 1, 2, 3, usize::MAX] {
        assert_error(buffer.fill_to(target, 9, state.token()), ErrorCode::Cancelled);
        assert_eq!(buffer.as_slice(), &[5]);
    }
    let mut zero_storage = [];
    let mut empty = Buffer::<u8, Building>::new(&mut zero_storage);
    assert_error(empty.fill_to(0, 8, state.token()), ErrorCode::Cancelled);
    assert_error(empty.fill_to(1, 8, state.token()), ErrorCode::Cancelled);
    assert_eq!(empty.len(), 0);
}

#[test]
fn production_step_cancellation_preserves_exact_completed_prefix() {
    let state = CancellationState::new();
    let mut storage = [MaybeUninit::<u64>::uninit(); 600];
    let mut buffer = Buffer::new(&mut storage);
    buffer.append(99).unwrap();
    buffer.fill_step(600, 7, state.token()).unwrap();
    assert_eq!(buffer.len(), 257);
    assert_eq!(buffer.read(0).unwrap(), 99);
    assert!(buffer.as_slice()[1..].iter().all(|&value| value == 7));
    assert_error(buffer.read(257), ErrorCode::InternalInvariantViolation);
    state.request_cancel();
    assert_error(buffer.fill_step(600, 8, state.token()), ErrorCode::Cancelled);
    assert_eq!(buffer.len(), 257);
    assert_eq!(buffer.read(0).unwrap(), 99);
    assert!(buffer.as_slice()[1..].iter().all(|&value| value == 7));
    buffer.fill_to(600, 8, CancellationToken::empty()).unwrap();
    assert!(buffer.as_slice()[257..].iter().all(|&value| value == 8));
}
