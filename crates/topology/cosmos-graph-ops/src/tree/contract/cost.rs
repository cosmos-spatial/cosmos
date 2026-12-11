//! 完整宿主十父的const报价；不采用旧probe或HOST整块常量。
use cosmos_foundation::{CancellationToken as T, Error, Result as R};
use cosmos_graph_checker::{CheckedSourceTree as C, SourceTreeNodePosition as P, SourceTreeNodeKind as J};
use cosmos_graph_schema::SourceTreeLayout as L;
use cosmos_index::{Position as SP, U64KeySource as Src};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{ResourceLedger as Ledger, LedgerSnapshot as Snapshot};
use super::{Counts,Outcome};
use super::super::{Plan,cost::arithmetic::{size as s,sum}};
type X64 = BufferLayout<u64>;
type X8 = BufferLayout<u8>;

pub(super) const fn outer<K>() -> Option<u64> {
    sum(&[(1,s::<&[u64]>()),(16,s::<u64>()),(1,s::<T<'_>>()),(1,s::<R<()>>()),(2,s::<Error>()),
        (2,s::<usize>()),(1,s::<R<u64>>()),(1,s::<Option<u64>>()),(1,s::<bool>()),(1,s::<R<Src<'_,K>>>()),
        (1,s::<Src<'_,K>>()),(1,s::<&Src<'_,K>>()),(1,s::<R<Plan>>()),(1,s::<Plan>()),(1,s::<L>()),
        (1,s::<X8>()),(1,s::<&L>()),(1,s::<X64>()),(1,s::<&X64>()),(1,s::<&X8>()),(1,s::<R<Ledger>>()),
        (1,s::<Ledger>()),(1,s::<&Ledger>()),(1,s::<R<Counts>>()),(2,s::<R<Outcome>>())])
}
pub(super) const fn run<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&[u64]>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),
        (1,s::<R<C<'_,'_,'_,K>>>()),(1,s::<C<'_,'_,'_,K>>()),(2,s::<R<Counts>>()),(1,s::<Error>())])
}
pub(super) const fn consume<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&[u64]>()),(1,s::<C<'_,'_,'_,K>>()),(1,s::<T<'_>>()),
        (1,s::<&C<'_,'_,'_,K>>()),(2,s::<R<Counts>>()),(1,s::<Error>())])
}
pub(super) const fn scan<K>() -> Option<u64> {
    sum(&[(1,s::<&C<'_,'_,'_,K>>()),(1,s::<&Src<'_,K>>()),(1,s::<&[u64]>()),(1,s::<T<'_>>()),
        (1,s::<R<()>>()),(1,s::<R<&[u64]>>()),(1,s::<&[u64]>()),(1,s::<R<usize>>()),(2,s::<usize>()),
        (3,s::<u64>()),(1,s::<&mut usize>()),(1,s::<&mut u64>()),(1,s::<R<bool>>()),(2,s::<bool>()),
        (1,s::<R<u64>>()),(1,s::<Counts>()),(1,s::<R<Counts>>()),(1,s::<Error>())])
}
pub(super) const fn step<K>() -> Option<u64> {
    sum(&[(1,s::<&C<'_,'_,'_,K>>()),(1,s::<&Src<'_,K>>()),(1,s::<&[u64]>()),(1,s::<u64>()),
        (5,s::<usize>()),(1,s::<&mut usize>()),(1,s::<&mut u64>()),(1,s::<T<'_>>()),(1,s::<R<()>>()),
        (4,s::<bool>()),(1,s::<R<P<'_,'_,'_,'_,K>>>()),(1,s::<P<'_,'_,'_,'_,K>>()),
        (1,s::<R<J<'_,'_,'_,'_,K>>>()),(1,s::<J<'_,'_,'_,'_,K>>()),(1,s::<SP<'_,K>>()),
        (1,s::<R<bool>>()),(1,s::<Error>())])
}
pub(super) const fn leaf<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&[u64]>()),(1,s::<SP<'_,K>>()),(1,s::<R<u64>>()),
        (3,s::<u64>()),(1,s::<R<usize>>()),(1,s::<usize>()),(1,s::<bool>()),(1,s::<R<()>>()),(1,s::<Error>())])
}
pub(super) const fn reference_index() -> Option<u64> {
    sum(&[(1,s::<u64>()),(1,s::<Option<usize>>()),(1,s::<usize>()),(1,s::<R<usize>>()),(1,s::<Error>())])
}
pub(super) const fn reference_read() -> Option<u64> {
    sum(&[(1,s::<&[u64]>()),(1,s::<usize>()),(1,s::<Option<&u64>>()),(1,s::<u64>()),(1,s::<R<u64>>()),(1,s::<Error>())])
}
pub(super) const fn finish() -> Option<u64> {
    sum(&[(2,s::<R<Counts>>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),(2,s::<R<()>>()),(3,s::<Error>()),
        (1,s::<Counts>()),(1,s::<Snapshot>()),(1,s::<Outcome>()),(1,s::<R<Outcome>>())])
}
pub(super) const fn drop_source<K>() -> Option<u64> { sum(&[(1,s::<Src<'_,K>>()),(1,s::<()>())]) }
pub(super) const fn terms<K>() -> [(u64,Option<u64>);10] {
    [(1,outer::<K>()),(1,run::<K>()),(1,consume::<K>()),(1,scan::<K>()),(1,step::<K>()),
     (1,leaf::<K>()),(1,reference_index()),(1,reference_read()),(1,finish()),(1,drop_source::<K>())]
}
pub(super) const fn parent<K>() -> Option<u64> { sum(&terms::<K>()) }
