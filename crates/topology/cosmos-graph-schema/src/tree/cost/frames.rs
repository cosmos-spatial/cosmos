//! 十二新完整父帧：参数、分支局部、聚合返回及Error均计完整类型。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_index::U64KeySource;
use cosmos_memory::BufferLayout;
use crate::{SourceTreeLayout as L, SourceTreeCandidateView as V};
use super::arithmetic::{size as s, sum};

type X = BufferLayout<u64>;

pub(super) const fn layout_new() -> Option<u64> {
    sum(&[(4,s::<u64>()),(1,s::<bool>()),(2,s::<Result<u64>>()),(1,s::<Result<X>>()),
        (1,s::<X>()),(1,s::<Result<usize>>()),(1,s::<usize>()),(1,s::<L>()),(1,s::<Error>()),(1,s::<Result<L>>())])
}
pub(super) const fn layout_node_count() -> Option<u64> { sum(&[(1,s::<&L>()),(1,s::<usize>())]) }
pub(super) const fn layout_element_count() -> Option<u64> { sum(&[(1,s::<&L>()),(1,s::<usize>())]) }
pub(super) const fn layout_allocation() -> Option<u64> { sum(&[(1,s::<&L>()),(1,s::<X>())]) }
pub(super) const fn view_new<K>() -> Option<u64> {
    sum(&[(1,s::<&U64KeySource<'_,K>>()),(1,s::<&[u64]>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<Result<()>>()),(1,s::<u64>()),(1,s::<Result<L>>()),(1,s::<L>()),(1,s::<&L>()),
        (2,s::<usize>()),(1,s::<bool>()),(1,s::<V<'_,'_,'_,K>>()),(1,s::<Error>()),(1,s::<Result<V<'_,'_,'_,K>>>())])
}
pub(super) const fn view_node_count<K>() -> Option<u64> { sum(&[(1,s::<&V<'_,'_,'_,K>>()),(1,s::<usize>())]) }
pub(super) const fn check_source<K>() -> Option<u64> {
    sum(&[(1,s::<&V<'_,'_,'_,K>>()),(1,s::<&U64KeySource<'_,K>>()),(2,s::<*const U64KeySource<'_,K>>()),
        (1,s::<bool>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(super) const fn ptr_eq<K>() -> Option<u64> { sum(&[(2,s::<*const U64KeySource<'_,K>>()),(1,s::<bool>())]) }
pub(super) const fn read_column<K>() -> Option<u64> {
    sum(&[(1,s::<&V<'_,'_,'_,K>>()),(4,s::<usize>()),(1,s::<&L>()),(1,s::<&[u64]>()),
        (1,s::<bool>()),(1,s::<Error>()),(1,s::<Result<u64>>())])
}
pub(super) const fn left_or_source_value<K>() -> Option<u64> {
    sum(&[(1,s::<&V<'_,'_,'_,K>>()),(2,s::<usize>()),(1,s::<Result<u64>>())])
}
pub(super) const fn right_value<K>() -> Option<u64> {
    sum(&[(1,s::<&V<'_,'_,'_,K>>()),(2,s::<usize>()),(1,s::<Result<u64>>())])
}
pub(super) const fn query() -> Option<u64> {
    sum(&[(2,s::<Result<u64>>()),(1,s::<Option<u64>>()),(4,s::<u64>()),(1,s::<bool>()),(2,s::<Error>())])
}
