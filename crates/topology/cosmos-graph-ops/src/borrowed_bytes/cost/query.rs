//! 树/图五项静态出口，严格消费全部实际子调用；O(1)，只const。
use super::{frames as h,leaves as l};
const fn scalar(h:Option<u64>)->Option<u64>{l::chain(h,&[cosmos_foundation::checked_u64_binary_control_cost(),cosmos_foundation::error_new_control_cost()])}
const fn to_u64()->Option<u64>{l::chain(h::to_u64(),&[cosmos_foundation::checked_usize_to_u64_control_cost(),cosmos_foundation::error_new_control_cost()])}
const fn add()->Option<u64>{scalar(h::add64())}
const fn sub()->Option<u64>{scalar(h::sub64())}
const fn mul()->Option<u64>{scalar(h::mul64())}
const fn make()->Option<u64>{l::chain(h::make_range(),&[sub(),add()])}
const fn slice<T>()->Option<u64>{l::chain(h::slice_range::<T>(),&[l::len::<T>(),to_u64(),mul(),l::as_ptr::<T>(),l::addr::<T>(),make()])}
/// 完整u64切片范围执行支持；未知/受检溢出为None，只供const/inline const消费。
pub(crate) const fn u64_slice_range_control_cost()->Option<u64>{l::sum(&[(1,h::u64_slice_range()),(1,slice::<u64>())])}
/// 完整u8切片实例；不跳过未知或零系数来源，只供const消费。
pub(crate) const fn u8_slice_range_control_cost()->Option<u64>{l::sum(&[(1,h::u8_slice_range()),(1,slice::<u8>())])}
/// 可选State范围执行支持，不读取原子值；全部子项必需，只供const消费。
pub(crate) const fn cancellation_range_control_cost()->Option<u64>{l::chain(h::cancellation_range(),&[to_u64(),l::from_ref(),l::addr::<cosmos_foundation::CancellationState>(),make()])}
const fn read<const N:usize>()->Option<u64>{l::chain(h::read_slot::<N>(),&[l::get(),cosmos_foundation::error_new_control_cost()])}
const fn write<const N:usize>()->Option<u64>{l::chain(h::write_slot::<N>(),&[l::get_mut(),cosmos_foundation::error_new_control_cost()])}
const fn validate<const N:usize>()->Option<u64>{l::chain(h::validate_ranges::<N>(),&[read::<N>(),cosmos_foundation::error_new_control_cost()])}
const fn sort<const N:usize>()->Option<u64>{l::chain(h::sort_ranges::<N>(),&[read::<N>(),write::<N>(),h::precedes()])}
const fn length()->Option<u64>{l::chain(h::range_length(),&[sub(),add()])}
const fn measure<const N:usize>()->Option<u64>{l::chain(h::measure_sorted::<N>(),&[read::<N>(),length(),add()])}
const fn fixed<const N:usize>()->Option<u64>{l::chain(h::union_fixed::<N>(),&[validate::<N>(),sort::<N>(),measure::<N>()])}
/// 两槽完整并集支持，含排序前全部验证；未计调用者数组，只供const消费。
pub(crate) const fn union_two_control_cost()->Option<u64>{l::sum(&[(1,h::union_two()),(1,fixed::<2>())])}
/// 完整十八槽实例，复用相同验证/排序/合计链；只供const消费。
pub(crate) const fn union_eighteen_control_cost()->Option<u64>{l::sum(&[(1,h::union_eighteen()),(1,fixed::<18>())])}
