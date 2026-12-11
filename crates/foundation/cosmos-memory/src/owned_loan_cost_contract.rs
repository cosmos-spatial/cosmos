use core::alloc::Layout;
use core::mem::{MaybeUninit, size_of};
use core::ptr::NonNull;

use crate::{BufferElement, Building, LoanBuffer, OwnedBuffer};
use crate::raw::RawAllocation;
use super::{as_ptr, from_parts, layout_size, loan_new, maximum, owned_loan_control_cost, raw_capacity, raw_storage, size, sum};

fn s<T>() -> u128 { size_of::<T>() as u128 }

/// 只用实际私有类型和另一组逐帧表达式作参考；不调用生产成本作为下界来源。
fn check<T: BufferElement>() {
    let layout = s::<&Layout>() + s::<usize>();
    let capacity = s::<&RawAllocation<T>>() + 3 * s::<usize>() + layout.max(s::<usize>());
    let pointer = s::<NonNull<MaybeUninit<T>>>() + s::<*mut MaybeUninit<T>>();
    let slice = s::<*mut MaybeUninit<T>>() + s::<usize>() + s::<&mut [MaybeUninit<T>]>();
    let storage = s::<&mut RawAllocation<T>>() + s::<*mut MaybeUninit<T>>()
        + s::<usize>() + s::<&mut [MaybeUninit<T>]>() + pointer.max(capacity).max(slice);
    let constructor = s::<&mut [MaybeUninit<T>]>() + s::<&mut usize>() + s::<LoanBuffer<'_, T>>();
    let owned = s::<&mut OwnedBuffer<T, Building>>() + s::<&mut [MaybeUninit<T>]>()
        + s::<&mut usize>() + s::<LoanBuffer<'_, T>>() + storage.max(constructor);

    assert_eq!(u128::from(layout_size().unwrap()), layout);
    assert_eq!(u128::from(raw_capacity::<T>().unwrap()), capacity);
    assert_eq!(u128::from(as_ptr::<T>().unwrap()), pointer);
    assert_eq!(u128::from(from_parts::<T>().unwrap()), slice);
    assert_eq!(u128::from(raw_storage::<T>().unwrap()), storage);
    assert_eq!(u128::from(loan_new::<T>().unwrap()), constructor);
    let actual = const { owned_loan_control_cost::<T>() };
    assert_eq!(u128::from(actual.unwrap()), owned);
    std::println!("Memory {}: Layout.size={layout} Raw.capacity={capacity} NonNull.as_ptr={pointer} from_raw_parts_mut={slice} Raw.storage_mut={storage} Loan.new={constructor} Owned.loan={owned}", core::any::type_name::<T>());
}

#[test]
fn actual_private_loan_frames_match_independent_u128_for_supported_elements() {
    check::<u8>();
    check::<u32>();
    check::<u64>();
}

#[test]
fn const_composition_rejects_overflow_and_unknown_non_dominant_terms() {
    assert_eq!(sum(&[(1, Some(u64::MAX)), (1, Some(1))]), None);
    assert_eq!(sum(&[(2, Some(u64::MAX))]), None);
    assert_eq!(sum(&[(0, None)]), None);
    assert_eq!(maximum(&[Some(u64::MAX), None]), None);
    assert_eq!(maximum(&[None, Some(u64::MAX)]), None);
    assert_eq!(sum(&[(1, Some(u64::MAX))]), Some(u64::MAX));
    assert_eq!(sum(&[(2, Some(u64::MAX / 2))]), Some(u64::MAX - 1));
    assert_eq!(maximum(&[Some(0), Some(u64::MAX)]), Some(u64::MAX));
    assert_eq!(size::<LoanBuffer<'_, u64>>(), u64::try_from(size_of::<LoanBuffer<'_, u64>>()).ok());
}
