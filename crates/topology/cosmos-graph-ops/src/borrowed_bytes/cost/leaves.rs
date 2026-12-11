//! 标准安全接口边界与严格const算术，不执行地址或数组操作。
use cosmos_foundation::CancellationState;
use super::super::BorrowedByteRange;
type Slot=Option<BorrowedByteRange>;
pub(super) const fn s<T>()->Option<u64>{let n=core::mem::size_of::<T>();if usize::BITS>64&&n>u64::MAX as usize{None}else{Some(n as u64)}}
/// 全部项先查未知再受检乘加；O(N)/O(1)，仅const，0×None仍拒绝。
pub(super) const fn sum(a:&[(u64,Option<u64>)])->Option<u64>{let mut i=0;let mut total=0_u64;while i<a.len(){let v=match a[i].1{Some(v)=>v,None=>return None};let p=match v.checked_mul(a[i].0){Some(v)=>v,None=>return None};total=match total.checked_add(p){Some(v)=>v,None=>return None};i+=1;}Some(total)}
/// 每个子项均必需；O(N)/O(1)，仅const，不吞非主导未知。
pub(super) const fn maximum(a:&[Option<u64>])->Option<u64>{let mut i=0;let mut peak=0;while i<a.len(){let v=match a[i]{Some(v)=>v,None=>return None};if v>peak{peak=v;}i+=1;}Some(peak)}
pub(super) const fn chain(h:Option<u64>,c:&[Option<u64>])->Option<u64>{sum(&[(1,h),(1,maximum(c))])}
pub(super) const fn len<T>()->Option<u64>{let intrinsic=sum(&[(1,s::<*const[T]>()),(1,s::<usize>())]);let metadata=sum(&[(1,s::<*const[T]>()),(1,s::<usize>()),(1,intrinsic)]);sum(&[(1,s::<&[T]>()),(1,s::<*const[T]>()),(1,s::<usize>()),(1,metadata)])}
pub(super) const fn as_ptr<T>()->Option<u64>{sum(&[(1,s::<&[T]>()),(1,s::<*const[T]>()),(1,s::<*const T>())])}
pub(super) const fn from_ref()->Option<u64>{sum(&[(1,s::<&CancellationState>()),(1,s::<*const CancellationState>())])}
pub(super) const fn addr<T>()->Option<u64>{let cast=sum(&[(1,s::<*const T>()),(1,s::<*const ()>())]);let transmute=sum(&[(1,s::<*const ()>()),(1,s::<usize>())]);chain(sum(&[(1,s::<*const T>()),(1,s::<*const ()>()),(1,s::<usize>())]),&[cast,transmute])}
pub(super) const fn get()->Option<u64>{let intrinsic=sum(&[(1,s::<&[Slot]>()),(1,s::<usize>()),(1,s::<&Slot>())]);let index=chain(sum(&[(1,s::<&[Slot]>()),(2,s::<usize>()),(1,s::<bool>()),(1,s::<&Slot>()),(1,s::<Option<&Slot>>())]),&[len::<Slot>(),intrinsic]);sum(&[(1,s::<&[Slot]>()),(1,s::<usize>()),(1,s::<Option<&Slot>>()),(1,index)])}
pub(super) const fn get_mut()->Option<u64>{let intrinsic=sum(&[(1,s::<&mut[Slot]>()),(1,s::<usize>()),(1,s::<&mut Slot>())]);let index=chain(sum(&[(1,s::<&mut[Slot]>()),(1,s::<&[Slot]>()),(2,s::<usize>()),(1,s::<bool>()),(1,s::<&mut Slot>()),(1,s::<Option<&mut Slot>>())]),&[len::<Slot>(),intrinsic]);sum(&[(1,s::<&mut[Slot]>()),(1,s::<usize>()),(1,s::<Option<&mut Slot>>()),(1,index)])}
