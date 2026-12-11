//! 仅const展开的完整尺寸清单；未知含0倍未知及加乘溢出均拒绝。
pub(super) const fn size<T>() -> Option<u64> { let bytes=core::mem::size_of::<T>(); if usize::BITS>64 && bytes>u64::MAX as usize {None} else {Some(bytes as u64)} }
pub(super) const fn sum(terms:&[(u64,Option<u64>)])->Option<u64>{let mut at=0;let mut total=0u64;while at<terms.len(){let value=match terms[at].1{Some(v)=>v,None=>return None};let value=match value.checked_mul(terms[at].0){Some(v)=>v,None=>return None};total=match total.checked_add(value){Some(v)=>v,None=>return None};at+=1;}Some(total)}
pub(super) const fn maximum(terms:&[Option<u64>])->Option<u64>{let mut at=0;let mut peak=0;while at<terms.len(){let value=match terms[at]{Some(v)=>v,None=>return None};if value>peak{peak=value;}at+=1;}Some(peak)}
