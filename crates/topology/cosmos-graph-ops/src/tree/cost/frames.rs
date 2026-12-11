//! 全部十个新生产父；参数、所有匹配槽、完整返回及普通帧传播Error。
use cosmos_foundation::{CancellationToken as T, Error, Result as R};
use cosmos_graph_checker::CheckedSourceTree as Ck;
use cosmos_graph_schema::SourceTreeLayout as L;
use cosmos_index::U64KeySource as Src;
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer as Loan};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger as Ledger};
use super::arithmetic::{size as s, sum};
type X64 = BufferLayout<u64>;
type X8 = BufferLayout<u8>;
type B64<'l> = BudgetedBuffer<'l,u64,Building>;
type B8<'l> = BudgetedBuffer<'l,u8,Building>;
type F<'l> = BudgetedBuffer<'l,u64,Frozen>;
type Plan = (L,X8);
type FR<'l> = core::result::Result<F<'l>,(Error,B64<'l>)>;
type CR<'s,'i,'l,K> = core::result::Result<Ck<'s,'i,'l,K>,(Error,F<'l>)>;

pub(super) const fn build<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),(1,s::<R<()>>()),(1,s::<u64>()),
        (1,s::<R<Plan>>()),(1,s::<Plan>()),(1,s::<L>()),(1,s::<X8>()),(1,s::<R<F<'_>>>()),
        (1,s::<F<'_>>()),(2,s::<R<Ck<'_,'_,'_,K>>>()),(1,s::<Error>())])
}
pub(super) const fn plan() -> Option<u64> {
    sum(&[(5,s::<u64>()),(1,s::<R<L>>()),(1,s::<L>()),(1,s::<&L>()),(2,s::<usize>()),
        (1,s::<R<u64>>()),(1,s::<bool>()),(1,s::<R<usize>>()),(1,s::<R<X8>>()),(1,s::<X8>()),
        (1,s::<Plan>()),(1,s::<R<Plan>>()),(1,s::<Error>())])
}
pub(super) const fn produce<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<L>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),(1,s::<&L>()),
        (1,s::<X64>()),(1,s::<R<B64<'_>>>()),(2,s::<B64<'_>>()),(1,s::<&mut B64<'_>>()),
        (1,s::<Loan<'_,u64>>()),(1,s::<&mut Loan<'_,u64>>()),(2,s::<R<()>>()),(3,s::<Error>()),
        (1,s::<usize>()),(1,s::<FR<'_>>()),(1,s::<F<'_>>()),(1,s::<(Error,B64<'_>)>()),(1,s::<R<F<'_>>>() )])
}
pub(super) const fn check<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(2,s::<F<'_>>()),(1,s::<X8>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),
        (1,s::<R<()>>()),(4,s::<Error>()),(1,s::<R<B8<'_>>>()),(2,s::<B8<'_>>()),
        (1,s::<CR<'_,'_,'_,K>>()),(1,s::<Ck<'_,'_,'_,K>>()),(1,s::<(Error,F<'_>)>()),
        (1,s::<R<Ck<'_,'_,'_,K>>>() )])
}
pub(super) const fn observe() -> Option<u64> {
    sum(&[(1,s::<T<'_>>()),(1,s::<bool>()),(1,s::<R<()>>()),(1,s::<Error>())])
}
pub(super) const fn to_u64() -> Option<u64> {
    sum(&[(1,s::<usize>()),(2,s::<Error>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>())])
}
pub(super) const fn add64() -> Option<u64> {
    sum(&[(2,s::<u64>()),(2,s::<Error>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>())])
}
pub(super) const fn query() -> Option<u64> {
    sum(&[(2,s::<Error>()),(3,s::<R<u64>>()),(4,s::<u64>()),(1,s::<Option<u64>>())])
}
pub(super) const fn combine() -> Option<u64> {
    sum(&[(5,s::<u64>()),(2,s::<Error>()),(1,s::<bool>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>())])
}
pub(super) const fn drop_building() -> Option<u64> { sum(&[(1,s::<B64<'_>>()),(1,s::<()>())]) }
