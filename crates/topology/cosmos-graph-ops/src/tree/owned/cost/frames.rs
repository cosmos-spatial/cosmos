//! 真实生产编排父，完整Result、聚合与成功模式均独立计量。
use cosmos_foundation::{CancellationToken as T, Error, Result as R};
use cosmos_graph_schema::{SourceTreeLayout as L0, OwnedSourceTreeLayout as L, SourceTreeCandidateView as V0};
use cosmos_graph_checker::{CheckedOwnedSourceTree as C, PreparedOwnedSourceTree as P};
use cosmos_index::U64KeySource as Src;
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer as Loan};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger as Ledger};
use super::arithmetic::{size as s,sum};
type X = BufferLayout<u64>;
type X8 = BufferLayout<u8>;
type F<'l> = BudgetedBuffer<'l,u64,Frozen>;
type B<'l> = BudgetedBuffer<'l,u64,Building>;
type B64<'l> = BudgetedBuffer<'l,u64,Building>;
type B8<'l> = BudgetedBuffer<'l,u8,Building>;
type Plan = (L0,L,X8);
type OP=Plan;
use cosmos_foundation::ErrorCode;
use cosmos_diagnostics::{ErrorFacts as EF,NumberFact as NF,MissingFact as MF,Site,Position,Trigger};
use super::super::failure::{TreeFailureNote as FN,TreeResult as N};
type FR<'l> = core::result::Result<F<'l>,(Error,B64<'l>)>;
type CR<'s,'i,'l,K> = core::result::Result<C<'s,'i,'l,K>,(Error,F<'l>)>;
type PR<'s,'i,'l,K> = core::result::Result<P<'l,K>,(Error,C<'s,'i,'l,K>)>;
pub(super) const fn plan() -> Option<u64> {
    sum(&[(5,s::<u64>()),(1,s::<R<L0>>()),(1,s::<L0>()),(1,s::<R<L>>()),(1,s::<L>()),(1,s::<&L0>()),(2,s::<usize>()),(1,s::<R<u64>>()),(1,s::<bool>()),(1,s::<R<usize>>()),(1,s::<R<X8>>()),(1,s::<X8>()),(1,s::<Plan>()),(1,s::<R<Plan>>()),(2,s::<Error>())])
}
pub(in crate::tree::owned) const fn prepare<K>()->Option<u64>{sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),(1,s::<R<()>>()),(1,s::<Error>()),(1,s::<u64>()),(1,s::<R<OP>>()),(2,s::<OP>()),(1,s::<Error>()),(1,s::<N<P<'_,K>>>()),(1,s::<P<'_,K>>()),(1,s::<FN>()),(1,s::<Error>()),(1,s::<R<P<'_,K>>>())])}
pub(in crate::tree::owned) const fn produce<K>()->Option<u64>{sum(&[(1,s::<&Src<'_,K>>()),(1,s::<L0>()),(1,s::<L>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),(1,s::<R<F<'_>>>()),(2,s::<F<'_>>()),(1,s::<Error>()),(1,s::<Site>()),(1,s::<N<()>>()),(1,s::<FN>()),(1,s::<&L>()),(1,s::<X>()),(1,s::<&X>()),(1,s::<u64>()),(1,s::<usize>()),(1,s::<R<B<'_>>>()),(2,s::<B<'_>>()),(1,s::<Error>()),(1,s::<NF>()),(1,s::<&F<'_>>()),(1,s::<&mut B<'_>>()),(1,s::<R<()>>()),(1,s::<Error>()),(1,s::<ErrorCode>()),(1,s::<Result<F<'_>,(Error,B<'_>)>>()),(1,s::<F<'_>>()),(1,s::<(Error,B<'_>)>()),(1,s::<Error>()),(1,s::<B<'_>>()),(4,s::<Site>()),(4,s::<Position>()),(4,s::<Trigger>()),(4,s::<NF>()),(4,s::<MF>()),(4,s::<FN>()),(1,s::<N<F<'_>>>())])}
pub(super) const fn copy<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&F<'_>>()),(1,s::<&mut B64<'_>>()),(1,s::<T<'_>>()),(1,s::<&[u64]>()),(1,s::<R<V0<'_,'_,'_,K>>>()),(1,s::<V0<'_,'_,'_,K>>()),(1,s::<&V0<'_,'_,'_,K>>()),(1,s::<Loan<'_,u64>>()),(1,s::<&mut Loan<'_,u64>>()),(2,s::<R<()>>()),(2,s::<Error>())])
}
pub(in crate::tree::owned) const fn check<K>()->Option<u64>{sum(&[(1,s::<&Src<'_,K>>()),(1,s::<F<'_>>()),(1,s::<X8>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),(1,s::<Site>()),(1,s::<N<()>>()),(1,s::<FN>()),(1,s::<&X8>()),(1,s::<u64>()),(1,s::<R<B8<'_>>>()),(2,s::<B8<'_>>()),(1,s::<Error>()),(1,s::<NF>()),(1,s::<Result<C<'_,'_,'_,K>,(Error,F<'_>)>>()),(1,s::<C<'_,'_,'_,K>>()),(1,s::<(Error,F<'_>)>()),(1,s::<Error>()),(1,s::<F<'_>>()),(1,s::<ErrorCode>()),(2,s::<Site>()),(2,s::<Position>()),(2,s::<Trigger>()),(2,s::<NF>()),(2,s::<MF>()),(2,s::<FN>()),(1,s::<N<C<'_,'_,'_,K>>>())])}
pub(in crate::tree::owned) const fn drop_frozen() -> Option<u64> {
    sum(&[(1,s::<F<'_>>()),(1,s::<()>())])
}
pub(in crate::tree::owned) const fn drop_building() -> Option<u64> {
    sum(&[(1,s::<B64<'_>>()),(1,s::<()>())])
}
pub(in crate::tree::owned) const fn drop_checked<K>() -> Option<u64> {
    sum(&[(1,s::<C<'_,'_,'_,K>>()),(1,s::<()>())])
}

pub(in crate::tree::owned) const fn error_facts<K>()->Option<u64>{sum(&[(1,s::<Error>()),(2,s::<MF>()),(1,s::<EF>())])}
pub(in crate::tree::owned) const fn failure_at<K>()->Option<u64>{sum(&[(1,s::<Error>()),(1,s::<Site>()),(1,s::<Position>()),(1,s::<Trigger>()),(1,s::<NF>()),(1,s::<MF>()),(1,s::<EF>()),(1,s::<FN>())])}
pub(in crate::tree::owned) const fn observe_at<K>()->Option<u64>{sum(&[(1,s::<T<'_>>()),(1,s::<Site>()),(1,s::<R<()>>()),(1,s::<Error>()),(1,s::<Site>()),(1,s::<Position>()),(1,s::<Trigger>()),(1,s::<NF>()),(1,s::<MF>()),(1,s::<FN>()),(1,s::<()>()),(1,s::<N<()>>())])}
pub(in crate::tree::owned) const fn prepare_planned<K>()->Option<u64>{sum(&[(1,s::<&Src<'_,K>>()),(1,s::<OP>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),(1,s::<L0>()),(1,s::<L>()),(1,s::<X8>()),(1,s::<N<F<'_>>>()),(2,s::<F<'_>>()),(1,s::<FN>()),(1,s::<N<C<'_,'_,'_,K>>>()),(2,s::<C<'_,'_,'_,K>>()),(1,s::<FN>()),(1,s::<N<P<'_,K>>>())])}
pub(in crate::tree::owned) const fn prepare_for_entry<K>()->Option<u64>{sum(&[(1,s::<&Src<'_,K>>()),(1,s::<OP>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),(1,s::<Site>()),(1,s::<N<()>>()),(1,s::<FN>()),(1,s::<N<P<'_,K>>>())])}
pub(in crate::tree::owned) const fn prepare_checked<K>()->Option<u64>{sum(&[(1,s::<C<'_,'_,'_,K>>()),(1,s::<&Src<'_,K>>()),(1,s::<Result<P<'_,K>,(Error,C<'_,'_,'_,K>)>>()),(1,s::<P<'_,K>>()),(1,s::<(Error,C<'_,'_,'_,K>)>()),(1,s::<Error>()),(1,s::<C<'_,'_,'_,K>>()),(1,s::<Site>()),(1,s::<Position>()),(1,s::<Trigger>()),(1,s::<NF>()),(1,s::<MF>()),(1,s::<FN>()),(1,s::<N<P<'_,K>>>())])}
