//! 联合检查完整父槽；成功模式与聚合返回各自保守计量。
use cosmos_foundation::{CancellationToken as T,Error,Result as R};
use cosmos_graph_schema::{OwnedSourceTreeCandidateView as V,SourceTreeCandidateView as V0};
use cosmos_index::{U64KeySource as Src,Position};
use cosmos_memory::{Building,Frozen};
use cosmos_runtime::BudgetedBuffer;
use super::super::CheckedOwnedSourceTree as C;
use super::arithmetic::{size as s,sum};
type A=&'static[u64];
type F<'l>=BudgetedBuffer<'l,u64,Frozen>;
type B8<'l>=BudgetedBuffer<'l,u8,Building>;
type CR<'s,'i,'l,K>=core::result::Result<C<'s,'i,'l,K>,(Error,F<'l>)>;
pub(super) const fn verify<K>() -> Option<u64> {
    // keys、verified 与函数完整返回各保留一份 Result<()>。
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&F<'_>>()),(1,s::<&mut B8<'_>>()),(1,s::<T<'_>>()),(1,s::<A>()),(1,s::<R<V<'_,'_,'_,K>>>()),(1,s::<V<'_,'_,'_,K>>()),(1,s::<&V<'_,'_,'_,K>>()),(3,s::<R<()>>()),(1,s::<R<V0<'_,'_,'_,K>>>()),(1,s::<V0<'_,'_,'_,K>>()),(1,s::<&V0<'_,'_,'_,K>>()),(2,s::<Error>())])
}
pub(super) const fn keys<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&V<'_,'_,'_,K>>()),(1,s::<T<'_>>()),(2,s::<R<()>>()),(1,s::<u64>()),(1,s::<Option<usize>>()),(3,s::<usize>()),(1,s::<&mut usize>()),(1,s::<R<bool>>()),(1,s::<bool>()),(2,s::<Error>())])
}
pub(super) const fn key_step<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&V<'_,'_,'_,K>>()),(5,s::<usize>()),(1,s::<&mut usize>()),(1,s::<T<'_>>()),(1,s::<R<()>>()),(5,s::<bool>()),(3,s::<R<u64>>()),(3,s::<u64>()),(1,s::<R<Position<'_,K>>>()),(1,s::<Position<'_,K>>()),(1,s::<R<bool>>()),(2,s::<Error>())])
}
pub(super) const fn check<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<F<'_>>()),(1,s::<B8<'_>>()),(1,s::<T<'_>>()),(1,s::<&F<'_>>()),(1,s::<&mut B8<'_>>()),(1,s::<R<()>>()),(2,s::<CR<'_,'_,'_,K>>()),(2,s::<Error>())])
}
pub(super) const fn finish_check<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<F<'_>>()),(1,s::<B8<'_>>()),(1,s::<R<()>>()),(1,s::<T<'_>>()),(3,s::<Error>()),(1,s::<(Error,F<'_>)>()),(2,s::<CR<'_,'_,'_,K>>())])
}
pub(super) const fn handoff<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<F<'_>>()),(1,s::<T<'_>>()),(1,s::<R<()>>()),(3,s::<Error>()),(1,s::<(Error,F<'_>)>()),(1,s::<C<'_,'_,'_,K>>()),(1,s::<CR<'_,'_,'_,K>>())])
}
pub(super) const fn drop_scratch() -> Option<u64> {
    sum(&[(1,s::<B8<'_>>()),(1,s::<()>())])
}
