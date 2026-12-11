//! 本入口静态尺寸与严格组合；无运行期费用表。
pub(in crate::tree::owned::terminal) const fn s<T>()->Option<u64>{let bytes=core::mem::size_of::<T>();if usize::BITS>64&&bytes>u64::MAX as usize{None}else{Some(bytes as u64)}}
/// 全部未知均传播，0×None拒绝，乘加受检；O(N)/O(1)，仅const。
pub(in crate::tree::owned::terminal) const fn sum(a:&[(u64,Option<u64>)])->Option<u64>{let mut i=0;let mut total=0_u64;while i<a.len(){let v=match a[i].1{Some(v)=>v,None=>return None};let p=match v.checked_mul(a[i].0){Some(v)=>v,None=>return None};total=match total.checked_add(p){Some(v)=>v,None=>return None};i+=1;}Some(total)}
/// 必需来源严格最大值；O(N)/O(1)，不吞非主导None，仅const。
pub(in crate::tree::owned::terminal) const fn maximum(a:&[Option<u64>])->Option<u64>{let mut i=0;let mut peak=0;while i<a.len(){let v=match a[i]{Some(v)=>v,None=>return None};if v>peak{peak=v;}i+=1;}Some(peak)}
