//! 十四操作完整父帧；每帧含全部参数、局部、完整返回及保守传播 Error。

use cosmos_foundation::{CancellationToken as T, Error, Result as R};
use cosmos_graph_schema::SourceTreeCandidateView as V;
use cosmos_index::U64KeySource as Src;
use cosmos_memory::{Bitmap, Building, Dirty, Frozen, LoanBuffer, MarkOutcome, Ready};
use cosmos_runtime::BudgetedBuffer;
use super::super::CheckedSourceTree as Ck;
use super::arithmetic::{size as s, sum};
type F<'l> = BudgetedBuffer<'l,u64,Frozen>;
type B8<'l> = BudgetedBuffer<'l,u8,Building>;
type L8<'a> = LoanBuffer<'a,u8>;
type D<'a> = Bitmap<'a,Dirty>;
type Rd<'a> = Bitmap<'a,Ready>;
type CR<'s,'i,'l,K> = core::result::Result<Ck<'s,'i,'l,K>,(Error,F<'l>)>;
type PR<'a> = core::result::Result<D<'a>,(Error,L8<'a>)>;
type RR<'a> = core::result::Result<Rd<'a>,(Error,D<'a>)>;

pub(super) const fn check<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<F<'_>>()),(1,s::<B8<'_>>()),(1,s::<T<'_>>()),
        (1,s::<&F<'_>>()),(1,s::<&mut B8<'_>>()),(1,s::<R<()>>()),(2,s::<CR<'_,'_,'_,K>>()),(1,s::<Error>())])
}
pub(super) const fn finish<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<F<'_>>()),(1,s::<B8<'_>>()),(1,s::<R<()>>()),(1,s::<T<'_>>()),
        (2,s::<Error>()),(1,s::<(Error,F<'_>)>()),(2,s::<CR<'_,'_,'_,K>>())])
}
pub(super) const fn handoff<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<F<'_>>()),(1,s::<T<'_>>()),(1,s::<R<()>>()),
        (2,s::<Error>()),(1,s::<(Error,F<'_>)>()),(1,s::<Ck<'_,'_,'_,K>>()),(1,s::<CR<'_,'_,'_,K>>())])
}
pub(super) const fn verify<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&F<'_>>()),(1,s::<&mut B8<'_>>()),(1,s::<T<'_>>()),
        (3,s::<R<()>>()),(1,s::<&[u64]>()),(1,s::<R<V<'_,'_,'_,K>>>()),(1,s::<V<'_,'_,'_,K>>()),
        (1,s::<&V<'_,'_,'_,K>>()),(2,s::<Error>())])
}
pub(super) const fn verify_view<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&V<'_,'_,'_,K>>()),(1,s::<&mut B8<'_>>()),(1,s::<T<'_>>()),
        (2,s::<R<()>>()),(4,s::<u64>()),(1,s::<usize>()),(1,s::<R<u64>>()),(1,s::<bool>()),
        (1,s::<R<Rd<'_>>>()),(1,s::<Rd<'_>>()),(1,s::<&mut Rd<'_>>()),(2,s::<Error>())])
}
pub(super) const fn prepare() -> Option<u64> {
    sum(&[(1,s::<&mut B8<'_>>()),(1,s::<u64>()),(1,s::<T<'_>>()),(1,s::<L8<'_>>()),(1,s::<PR<'_>>()),
        (2,s::<D<'_>>()),(1,s::<(Error,L8<'_>)>()),(1,s::<Error>()),(1,s::<L8<'_>>()),(1,s::<RR<'_>>()),
        (2,s::<Rd<'_>>()),(1,s::<(Error,D<'_>)>()),(1,s::<Error>()),(1,s::<D<'_>>()),(1,s::<R<Rd<'_>>>()),(1,s::<Error>())])
}
pub(super) const fn scan_loop<K>() -> Option<u64> {
    sum(&[(1,s::<&V<'_,'_,'_,K>>()),(3,s::<u64>()),(1,s::<&mut Rd<'_>>()),(1,s::<T<'_>>()),
        (1,s::<usize>()),(1,s::<&mut usize>()),(1,s::<&mut Rd<'_>>()),(1,s::<R<bool>>()),(1,s::<bool>()),(1,s::<R<()>>()),(1,s::<Error>())])
}
pub(super) const fn step<K>() -> Option<u64> {
    sum(&[(1,s::<&V<'_,'_,'_,K>>()),(3,s::<u64>()),(1,s::<&mut Rd<'_>>()),(1,s::<&mut usize>()),(1,s::<T<'_>>()),
        (1,s::<R<()>>()),(5,s::<usize>()),(5,s::<bool>()),(1,s::<R<u64>>()),(3,s::<u64>()),(1,s::<R<bool>>()),(1,s::<Error>())])
}
pub(super) const fn branch() -> Option<u64> {
    sum(&[(4,s::<u64>()),(1,s::<&mut Rd<'_>>()),(1,s::<bool>()),(2,s::<u64>()),(2,s::<R<()>>()),(1,s::<Error>())])
}
pub(super) const fn leaf() -> Option<u64> {
    sum(&[(3,s::<u64>()),(1,s::<&mut Rd<'_>>()),(1,s::<bool>()),(1,s::<R<u64>>()),(1,s::<u64>()),(2,s::<R<()>>()),(1,s::<Error>())])
}
pub(super) const fn mark() -> Option<u64> {
    sum(&[(1,s::<&mut Rd<'_>>()),(1,s::<u64>()),(1,s::<R<MarkOutcome>>()),(1,s::<MarkOutcome>()),(1,s::<R<()>>()),(1,s::<Error>())])
}
pub(super) const fn packed<K>() -> Option<u64> {
    sum(&[(1,s::<&Ck<'_,'_,'_,K>>()),(1,s::<&Src<'_,K>>()),(2,s::<*const Src<'_,K>>()),(1,s::<bool>()),
        (1,s::<&F<'_>>()),(1,s::<&[u64]>()),(1,s::<R<&[u64]>>()),(1,s::<Error>())])
}
pub(super) const fn to_u64() -> Option<u64> {
    sum(&[(1,s::<usize>()),(2,s::<Error>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>())])
}
pub(super) const fn add64() -> Option<u64> {
    sum(&[(2,s::<u64>()),(2,s::<Error>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>())])
}
pub(super) const fn observe() -> Option<u64> {
    sum(&[(1,s::<T<'_>>()),(1,s::<bool>()),(1,s::<R<()>>()),(1,s::<Error>())])
}
