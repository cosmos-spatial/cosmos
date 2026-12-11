use super::{TypedScratch, typed_scratch_allocation_bytes};
use crate::raw::counts;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};

#[repr(align(64))]
struct Aligned<'a>(&'a u64);

#[test]
fn typed_scratch_tracks_initialized_borrowed_prefix_and_real_system_release() {
    let values = [7, 9];
    let (allocations, releases) = counts();
    assert_eq!(typed_scratch_allocation_bytes::<Aligned<'_>>(2).unwrap(), 128);
    let mut scratch = TypedScratch::try_allocate(2).unwrap();
    assert!(scratch.as_slice().is_empty());
    scratch.push(Aligned(&values[0])).unwrap();
    assert_eq!(scratch.as_slice().len(), 1);
    assert_eq!(scratch.as_slice().as_ptr().addr() % 64, 0);
    scratch.as_mut_slice()[0] = Aligned(&values[1]);
    scratch.push(Aligned(&values[0])).unwrap();
    assert_eq!([*scratch.as_slice()[0].0, *scratch.as_slice()[1].0], [9, 7]);
    assert_eq!(scratch.push(Aligned(&values[0])).unwrap_err().code, ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(counts(), (allocations + 1, releases));
    drop(scratch);
    assert_eq!(counts(), (allocations + 1, releases + 1));
}

#[test]
fn typed_scratch_rejects_invalid_element_or_layout_before_system_allocation() {
    let counts_before = counts();
    let empty = TypedScratch::<Aligned<'_>>::try_allocate(0).unwrap();
    assert_eq!(empty.as_slice().as_ptr().addr() % 64, 0);
    drop(empty);
    assert_eq!(TypedScratch::<()>::try_allocate(0).err().unwrap().code, ErrorCode::ContractMismatch);
    assert_eq!(TypedScratch::<Vec<u8>>::try_allocate(1).err().unwrap().code, ErrorCode::ContractMismatch);
    assert_eq!(TypedScratch::<u64>::try_allocate(usize::MAX).err().unwrap().code, ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(counts(), counts_before);
}

#[test]
fn typed_scratch_fill_crosses_a_chunk_without_exposing_extra_elements() {
    let mut scratch = TypedScratch::try_allocate(514).unwrap();
    let active = CancellationToken::empty();
    scratch.push(9u32).unwrap();
    scratch.fill_to(258, 3, active).unwrap();
    assert_eq!(scratch.as_slice(), [vec![9], vec![3; 257]].concat());
    let cancelled = CancellationState::new();
    cancelled.request_cancel();
    assert_eq!(scratch.fill_to(514, 7, cancelled.token()).unwrap_err().code, ErrorCode::Cancelled);
    assert_eq!(scratch.fill_to(515, 7, active).unwrap_err().code, ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(scratch.as_slice().len(), 258);
    scratch.fill_to(514, 7, active).unwrap();
    assert_eq!(scratch.as_mut_slice()[258..], [7; 256]);
}
