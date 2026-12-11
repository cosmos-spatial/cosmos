//! 具名树/图十九父的完整源码对象槽；仅const，不含调用者数组。
use cosmos_foundation::{Error,ErrorCode,Result as R,CancellationState as State};
use super::{leaves::{s,sum},super::BorrowedByteRange as Range};
type Slot=Option<Range>;
pub(super) const fn to_u64()->Option<u64>{sum(&[(1,s::<usize>()),(1,s::<Option<u64>>()),(1,s::<u64>()),(1,s::<ErrorCode>()),(1,s::<Error>()),(1,s::<R<u64>>())])}
pub(super) const fn add64()->Option<u64>{sum(&[(3,s::<u64>()),(1,s::<Option<u64>>()),(1,s::<ErrorCode>()),(1,s::<Error>()),(1,s::<R<u64>>())])}
pub(super) const fn sub64()->Option<u64>{sum(&[(3,s::<u64>()),(1,s::<Option<u64>>()),(1,s::<ErrorCode>()),(1,s::<Error>()),(1,s::<R<u64>>())])}
pub(super) const fn mul64()->Option<u64>{sum(&[(3,s::<u64>()),(1,s::<Option<u64>>()),(1,s::<ErrorCode>()),(1,s::<Error>()),(1,s::<R<u64>>())])}
pub(super) const fn make_range()->Option<u64>{sum(&[(4,s::<u64>()),(1,s::<bool>()),(2,s::<R<u64>>()),(2,s::<Error>()),(1,s::<Range>()),(2,s::<Slot>()),(1,s::<R<Slot>>())])}
pub(super) const fn slice_range<T>()->Option<u64>{sum(&[(1,s::<&[T]>()),(3,s::<usize>()),(1,s::<bool>()),(4,s::<R<u64>>()),(4,s::<u64>()),(1,s::<*const T>()),(4,s::<Error>()),(1,s::<Slot>()),(1,s::<R<Slot>>())])}
pub(super) const fn u64_slice_range()->Option<u64>{sum(&[(1,s::<&[u64]>()),(1,s::<R<Slot>>())])}
pub(super) const fn u8_slice_range()->Option<u64>{sum(&[(1,s::<&[u8]>()),(1,s::<R<Slot>>())])}
pub(super) const fn cancellation_range()->Option<u64>{sum(&[(1,s::<Option<&State>>()),(1,s::<&State>()),(2,s::<usize>()),(2,s::<R<u64>>()),(2,s::<u64>()),(1,s::<*const State>()),(2,s::<Error>()),(1,s::<Slot>()),(1,s::<R<Slot>>())])}
pub(super) const fn read_slot<const N:usize>()->Option<u64>{sum(&[(1,s::<&[Slot;N]>()),(1,s::<usize>()),(1,s::<&[Slot]>()),(1,s::<Option<&Slot>>()),(1,s::<&Slot>()),(1,s::<Slot>()),(1,s::<ErrorCode>()),(1,s::<Error>()),(1,s::<R<Slot>>())])}
pub(super) const fn write_slot<const N:usize>()->Option<u64>{sum(&[(1,s::<&mut[Slot;N]>()),(1,s::<usize>()),(1,s::<Slot>()),(1,s::<&mut[Slot]>()),(1,s::<Option<&mut Slot>>()),(1,s::<&mut Slot>()),(1,s::<ErrorCode>()),(1,s::<Error>()),(1,s::<R<()>>()),(1,s::<()>())])}
pub(super) const fn precedes()->Option<u64>{sum(&[(2,s::<Slot>()),(2,s::<Range>()),(2,s::<u64>()),(1,s::<bool>())])}
pub(super) const fn validate_ranges<const N:usize>()->Option<u64>{sum(&[(1,s::<&[Slot;N]>()),(1,s::<usize>()),(1,s::<R<Slot>>()),(1,s::<Slot>()),(1,s::<Range>()),(2,s::<u64>()),(2,s::<bool>()),(1,s::<ErrorCode>()),(2,s::<Error>()),(1,s::<R<()>>()),(1,s::<()>())])}
pub(super) const fn sort_ranges<const N:usize>()->Option<u64>{sum(&[(3,s::<&mut[Slot;N]>()),(2,s::<&[Slot;N]>()),(3,s::<usize>()),(2,s::<R<Slot>>()),(2,s::<Slot>()),(3,s::<bool>()),(3,s::<R<()>>()),(4,s::<Error>()),(1,s::<()>())])}
pub(super) const fn range_length()->Option<u64>{sum(&[(1,s::<Range>()),(3,s::<u64>()),(2,s::<R<u64>>()),(1,s::<Error>())])}
pub(super) const fn measure_sorted<const N:usize>()->Option<u64>{sum(&[(1,s::<&[Slot;N]>()),(1,s::<usize>()),(4,s::<u64>()),(5,s::<Slot>()),(1,s::<R<Slot>>()),(3,s::<Range>()),(3,s::<bool>()),(4,s::<R<u64>>()),(4,s::<Error>())])}
pub(super) const fn union_fixed<const N:usize>()->Option<u64>{sum(&[(2,s::<&mut[Slot;N]>()),(2,s::<&[Slot;N]>()),(2,s::<R<()>>()),(2,s::<Error>()),(1,s::<R<u64>>())])}
pub(super) const fn union_two()->Option<u64>{sum(&[(1,s::<&mut[Slot;2]>()),(1,s::<R<u64>>())])}
pub(super) const fn union_eighteen()->Option<u64>{sum(&[(1,s::<&mut[Slot;18]>()),(1,s::<R<u64>>())])}
