//! Reader、位置与类型化节点完整槽。
use cosmos_foundation::{CancellationToken as T,Error,Result as R};
use cosmos_graph_schema::{OwnedSourceTreeLayout as L,SourceTreeCandidateView as V0};
use cosmos_index::{U64KeySource as Src,Position};
use cosmos_memory::SharedBuffer as SB;
use super::super::{OwnedSourceTreeResult as G,OwnedSourceTreeReader as RR,OwnedSourceTreeNodePosition as NP,OwnedSourceTreeNodeKind as NK};
use super::arithmetic::{size as s,sum};
type A=&'static[u64];type Parts=(L,A,A);
pub(super) const fn reader<K>() -> Option<u64> {
    sum(&[(1,s::<&G<K>>()),(1,s::<&SB<u64>>()),(3,s::<A>()),(1,s::<T<'_>>()),(1,s::<R<Parts>>()),(1,s::<Parts>()),(1,s::<L>()),(1,s::<R<Src<'_,K>>>()),(1,s::<Src<'_,K>>()),(1,s::<RR<'_,K>>()),(1,s::<R<RR<'_,K>>>()),(4,s::<Error>())])
}
pub(super) const fn view<K>() -> Option<u64> {
    sum(&[(1,s::<&RR<'_,K>>()),(1,s::<&Src<'_,K>>()),(1,s::<A>()),(1,s::<T<'_>>()),(2,s::<R<V0<'_,'_,'_,K>>>()),(1,s::<V0<'_,'_,'_,K>>()),(3,s::<Error>())])
}
pub(super) const fn source_count<K>() -> Option<u64> {
    sum(&[(1,s::<&RR<'_,K>>()),(1,s::<&Src<'_,K>>()),(1,s::<u64>())])
}
pub(super) const fn source_position<K>() -> Option<u64> {
    sum(&[(1,s::<&RR<'_,K>>()),(1,s::<u64>()),(1,s::<&Src<'_,K>>()),(1,s::<R<Position<'_,K>>>()),(2,s::<Error>())])
}
pub(super) const fn read_source<K>() -> Option<u64> {
    sum(&[(1,s::<&RR<'_,K>>()),(1,s::<Position<'_,K>>()),(1,s::<&Src<'_,K>>()),(1,s::<R<u64>>()),(2,s::<Error>())])
}
pub(super) const fn count<K>() -> Option<u64> {
    sum(&[(1,s::<&RR<'_,K>>()),(1,s::<R<V0<'_,'_,'_,K>>>()),(1,s::<V0<'_,'_,'_,K>>()),(1,s::<&V0<'_,'_,'_,K>>()),(1,s::<usize>()),(1,s::<R<usize>>()),(2,s::<Error>())])
}
pub(super) const fn position<K>() -> Option<u64> {
    sum(&[(1,s::<&RR<'_,K>>()),(2,s::<usize>()),(1,s::<R<usize>>()),(1,s::<bool>()),(1,s::<NP<'_,'_,K>>()),(1,s::<R<NP<'_,'_,K>>>()),(2,s::<Error>())])
}
pub(super) const fn read<K>() -> Option<u64> {
    sum(&[(1,s::<&RR<'_,K>>()),(3,s::<NP<'_,'_,K>>()),(2,s::<*const RR<'_,K>>()),(2,s::<*const ()>()),(3,s::<bool>()),(4,s::<usize>()),(1,s::<R<V0<'_,'_,'_,K>>>()),(1,s::<V0<'_,'_,'_,K>>()),(1,s::<&V0<'_,'_,'_,K>>()),(1,s::<R<u64>>()),(2,s::<u64>()),(1,s::<&Src<'_,K>>()),(1,s::<R<Position<'_,K>>>()),(1,s::<Position<'_,K>>()),(1,s::<R<usize>>()),(1,s::<NK<'_,'_,K>>()),(1,s::<R<NK<'_,'_,K>>>()),(2,s::<Error>())])
}
pub(super) const fn convert() -> Option<u64> {
    sum(&[(1,s::<u64>()),(1,s::<Option<usize>>()),(1,s::<usize>()),(1,s::<R<usize>>()),(2,s::<Error>())])
}
pub(super) const fn index<K>() -> Option<u64> {
    sum(&[(1,s::<NP<'_,'_,K>>()),(1,s::<usize>())])
}
pub(super) const fn clone_position<K>() -> Option<u64> {
    sum(&[(1,s::<&NP<'_,'_,K>>()),(2,s::<NP<'_,'_,K>>())])
}
pub(super) const fn pointer() -> Option<u64> {
    sum(&[(2,s::<*const ()>()),(1,s::<bool>())])
}
