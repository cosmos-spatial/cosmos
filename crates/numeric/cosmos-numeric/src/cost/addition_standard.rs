//! 安全 get_mut/RangeTo::get 的本机完整标准链，位置见 README/任务附件。
//! 裸指针仅为 size_of 描述，不执行 unsafe；intrinsic 是具名可信终点。
//! 每函数完整 H 加最深串行子链，严格 None；此模型不是机器栈或 ABI 上界。

use core::ops::{Range, RangeTo};
use super::arithmetic::{frame, size};

pub(super) const fn get_mut_intrinsic() -> Option<u64> {
    frame(&[(1,size::<&mut [u32]>()),(1,size::<usize>()),(1,size::<&mut u32>())], &[])
}
pub(super) const fn index_mut(children: &[Option<u64>;2]) -> Option<u64> {
    frame(&[(2,size::<usize>()),(1,size::<&mut [u32]>()),(1,size::<&[u32]>()),
        (1,size::<bool>()),(1,size::<&mut u32>()),(1,size::<Option<&mut u32>>())], children)
}
pub(super) const fn get_mut(child: Option<u64>) -> Option<u64> {
    frame(&[(1,size::<&mut [u32]>()),(1,size::<usize>()),(1,size::<Option<&mut u32>>())], &[child])
}
pub(super) const fn get_mut_cost(len: Option<u64>) -> Option<u64> {
    get_mut(index_mut(&[len,get_mut_intrinsic()]))
}
pub(super) const fn unchecked_sub_intrinsic() -> Option<u64> { frame(&[(3,size::<usize>())], &[]) }
pub(super) const fn checked_sub(child: Option<u64>) -> Option<u64> {
    frame(&[(3,size::<usize>()),(1,size::<bool>()),(1,size::<Option<usize>>())], &[child])
}
pub(super) const fn offset_intrinsic() -> Option<u64> {
    frame(&[(2,size::<*const u32>()),(1,size::<usize>())], &[])
}
pub(super) const fn aggregate_intrinsic() -> Option<u64> {
    frame(&[(1,size::<*const u32>()),(1,size::<usize>()),(1,size::<*const [u32]>())], &[])
}
pub(super) const fn offset_len(children: &[Option<u64>;2]) -> Option<u64> {
    frame(&[(2,size::<*const [u32]>()),(2,size::<usize>()),(2,size::<*const u32>())], children)
}
pub(super) const fn range_get(children: &[Option<u64>;3]) -> Option<u64> {
    frame(&[(1,size::<Range<usize>>()),(2,size::<&[u32]>()),(1,size::<Option<usize>>()),
        (2,size::<usize>()),(2,size::<bool>()),(2,size::<*const [u32]>()),
        (1,size::<Option<&[u32]>>())], children)
}
pub(super) const fn range_to(child: Option<u64>) -> Option<u64> {
    frame(&[(1,size::<RangeTo<usize>>()),(1,size::<&[u32]>()),
        (1,size::<Range<usize>>()),(1,size::<Option<&[u32]>>())], &[child])
}
pub(super) const fn slice_range_to(child: Option<u64>) -> Option<u64> {
    frame(&[(1,size::<&[u32]>()),(1,size::<RangeTo<usize>>()),(1,size::<Option<&[u32]>>())], &[child])
}
pub(super) const fn range_to_cost(len: Option<u64>) -> Option<u64> {
    slice_range_to(range_to(range_get(&[checked_sub(unchecked_sub_intrinsic()),len,
        offset_len(&[offset_intrinsic(),aggregate_intrinsic()]) ])))
}
