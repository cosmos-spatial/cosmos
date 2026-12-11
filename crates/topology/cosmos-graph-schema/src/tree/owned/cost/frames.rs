//! 参数、成功模式、目标绑定、完整返回分别计入；不是机器栈测量。
use cosmos_foundation::{CancellationToken as T, Error, Result as R};
use cosmos_index::U64KeySource as Src;
use cosmos_memory::BufferLayout;
use crate::{SourceTreeLayout as L0, SourceTreeCandidateView as V0};
use super::super::{OwnedSourceTreeLayout as L, OwnedSourceTreeCandidateView as V};
use super::arithmetic::{size as s, sum};
type A = &'static [u64];
type X = BufferLayout<u64>;
type Parts = (L,A,A);
pub(super) const fn layout_new() -> Option<u64> {
    sum(&[(4,s::<u64>()),(1,s::<R<L0>>()),(1,s::<L0>()),(1,s::<&L0>()),(2,s::<usize>()),(2,s::<R<u64>>()),(1,s::<R<X>>()),(1,s::<X>()),(1,s::<R<usize>>()),(1,s::<L>()),(1,s::<R<L>>()),(2,s::<Error>())])
}
pub(super) const fn read_header() -> Option<u64> {
    sum(&[(1,s::<A>()),(1,s::<usize>()),(1,s::<Option<&u64>>()),(1,s::<u64>()),(1,s::<R<u64>>()),(2,s::<Error>())])
}
pub(super) const fn decode() -> Option<u64> {
    sum(&[(5,s::<A>()),(1,s::<T<'_>>()),(1,s::<R<()>>()),(1,s::<R<u64>>()),(1,s::<u64>()),(1,s::<R<L>>()),(1,s::<L>()),(1,s::<&L>()),(3,s::<usize>()),(1,s::<bool>()),(1,s::<core::ops::Range<usize>>()),(2,s::<Option<A>>()),(1,s::<core::ops::RangeFrom<usize>>()),(1,s::<Parts>()),(1,s::<R<Parts>>()),(2,s::<Error>())])
}
pub(super) const fn view_new<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(3,s::<A>()),(1,s::<T<'_>>()),(1,s::<R<Parts>>()),(1,s::<Parts>()),(1,s::<L>()),(2,s::<u64>()),(1,s::<usize>()),(1,s::<R<u64>>()),(1,s::<bool>()),(1,s::<V<'_,'_,'_,K>>()),(1,s::<R<V<'_,'_,'_,K>>>()),(2,s::<Error>())])
}
pub(super) const fn check_source<K>() -> Option<u64> {
    sum(&[(1,s::<&V<'_,'_,'_,K>>()),(1,s::<&Src<'_,K>>()),(2,s::<*const Src<'_,K>>()),(1,s::<bool>()),(1,s::<R<()>>()),(2,s::<Error>())])
}
pub(super) const fn key_value<K>() -> Option<u64> {
    sum(&[(1,s::<&V<'_,'_,'_,K>>()),(4,s::<usize>()),(1,s::<bool>()),(1,s::<A>()),(1,s::<R<u64>>()),(2,s::<Error>())])
}
pub(super) const fn tree_view<K>() -> Option<u64> {
    sum(&[(1,s::<&V<'_,'_,'_,K>>()),(1,s::<T<'_>>()),(1,s::<usize>()),(3,s::<A>()),(1,s::<core::ops::RangeFrom<usize>>()),(1,s::<Option<A>>()),(1,s::<R<V0<'_,'_,'_,K>>>()),(2,s::<Error>())])
}
pub(super) const fn tree_start() -> Option<u64> {
    sum(&[(1,s::<&L>()),(1,s::<usize>())])
}
pub(super) const fn element_count() -> Option<u64> {
    sum(&[(1,s::<&L>()),(1,s::<&X>()),(1,s::<usize>())])
}
pub(super) const fn allocation() -> Option<u64> {
    sum(&[(1,s::<&L>()),(1,s::<X>())])
}
pub(super) const fn pointer<K>() -> Option<u64> {
    sum(&[(2,s::<*const Src<'_,K>>()),(1,s::<bool>())])
}
