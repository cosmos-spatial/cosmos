//! 十一个完整源码父帧；全部参数、局部、完整返回及适用传播Error。
use cosmos_foundation::{CancellationToken as T, Error, Result as R};
use cosmos_graph_schema::SourceTreeCandidateView as V;
use cosmos_index::{Position as SP, U64KeySource as Src};
use cosmos_memory::{Frozen, OwnedBuffer};
use cosmos_runtime::BudgetedBuffer;
use super::super::{CheckedSourceTree as C, SourceTreeNodePosition as P, SourceTreeNodeKind as J};
use super::arithmetic::{size as s, sum};
type F<'l> = BudgetedBuffer<'l, u64, Frozen>;

pub(super) const fn view<K>() -> Option<u64> {
    sum(&[(1,s::<&C<'_,'_,'_,K>>()),(1,s::<&Src<'_,K>>()),(1,s::<&F<'_>>()),(1,s::<&[u64]>()),
        (1,s::<T<'_>>()),(2,s::<R<V<'_,'_,'_,K>>>()),(1,s::<V<'_,'_,'_,K>>()),(2,s::<Error>())])
}
pub(super) const fn count<K>() -> Option<u64> {
    sum(&[(1,s::<&C<'_,'_,'_,K>>()),(1,s::<R<V<'_,'_,'_,K>>>()),(1,s::<V<'_,'_,'_,K>>()),
        (1,s::<&V<'_,'_,'_,K>>()),(1,s::<usize>()),(1,s::<R<usize>>()),(1,s::<Error>())])
}
pub(super) const fn position<K>() -> Option<u64> {
    sum(&[(1,s::<&C<'_,'_,'_,K>>()),(2,s::<usize>()),(1,s::<R<usize>>()),(1,s::<bool>()),
        (1,s::<P<'_,'_,'_,'_,K>>()),(1,s::<R<P<'_,'_,'_,'_,K>>>()),(1,s::<Error>())])
}
pub(super) const fn read<K>() -> Option<u64> {
    sum(&[(1,s::<&C<'_,'_,'_,K>>()),(1,s::<P<'_,'_,'_,'_,K>>()),(2,s::<*const C<'_,'_,'_,K>>()),
        (2,s::<*const ()>()),(3,s::<bool>()),(4,s::<usize>()),(1,s::<R<V<'_,'_,'_,K>>>()),
        (1,s::<V<'_,'_,'_,K>>()),(1,s::<&V<'_,'_,'_,K>>()),(1,s::<R<u64>>()),(2,s::<u64>()),
        (1,s::<&Src<'_,K>>()),(1,s::<R<SP<'_,K>>>()),(1,s::<SP<'_,K>>()),(1,s::<R<usize>>()),
        (2,s::<P<'_,'_,'_,'_,K>>()),(1,s::<J<'_,'_,'_,'_,K>>()),(1,s::<R<J<'_,'_,'_,'_,K>>>()),(1,s::<Error>())])
}
pub(super) const fn to_node_index() -> Option<u64> {
    sum(&[(1,s::<u64>()),(1,s::<Option<usize>>()),(1,s::<usize>()),(1,s::<R<usize>>()),(1,s::<Error>())])
}
pub(super) const fn index<K>() -> Option<u64> {
    sum(&[(1,s::<P<'_,'_,'_,'_,K>>()),(1,s::<usize>()),(1,s::<Error>())])
}
pub(super) const fn clone<K>() -> Option<u64> {
    sum(&[(1,s::<&P<'_,'_,'_,'_,K>>()),(2,s::<P<'_,'_,'_,'_,K>>()),(1,s::<Error>())])
}
pub(super) const fn query() -> Option<u64> {
    sum(&[(2,s::<Error>()),(3,s::<R<u64>>()),(4,s::<u64>()),(1,s::<Option<u64>>())])
}
pub(super) const fn combine() -> Option<u64> {
    sum(&[(5,s::<u64>()),(2,s::<Error>()),(1,s::<bool>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>())])
}
pub(super) const fn slice() -> Option<u64> {
    sum(&[(1,s::<&F<'_>>()),(1,s::<&OwnedBuffer<u64,Frozen>>()),(2,s::<&[u64]>() )])
}
pub(super) const fn ptr_eq() -> Option<u64> { sum(&[(2,s::<*const ()>()),(1,s::<bool>())]) }
