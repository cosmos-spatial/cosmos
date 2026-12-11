//! 本树宿主的完整新帧，直接复用已有copy父帧和受检const聚合。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_graph_schema::SourceTreeCandidateView;
use cosmos_index::{U64KeySource, u64_schema_support_costs};
use cosmos_memory::{BufferLayout, Building, LoanBuffer};
use cosmos_runtime::{BudgetedBuffer, LedgerSnapshot, ResourceLedger};
use super::shared_cost::{sum, maximum, h_copy_loop, h_copy_step};

pub type Outcome = (Result<()>,LedgerSnapshot);
type X = BufferLayout<u64>;
type Owner = BudgetedBuffer<'static,u64,Building>;

const fn s<T>() -> Option<u64> {
    let bytes = core::mem::size_of::<T>();
    if usize::BITS > 64 && bytes > u64::MAX as usize { None } else { Some(bytes as u64) }
}

pub const fn h_out() -> Option<u64> {
    sum(&[(17,s::<u64>()),(2,s::<&[u64]>()),(1,s::<CancellationToken<'_>>()),(3,s::<usize>()),
        (1,s::<bool>()),(1,s::<Option<u64>>()),(1,s::<Result<u64>>()),(2,s::<Error>()),
        (1,s::<Result<X>>()),(1,s::<X>()),(1,s::<Result<ResourceLedger>>()),(1,s::<ResourceLedger>()),
        (2,s::<Result<()>>()),(1,s::<LedgerSnapshot>()),(1,s::<Outcome>()),(1,s::<Result<Outcome>>())])
}
pub const fn h_run<K>() -> Option<u64> {
    sum(&[(2,s::<&[u64]>()),(1,s::<X>()),(1,s::<&ResourceLedger>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<bool>()),(1,s::<Result<U64KeySource<'_,K>>>()),(1,s::<U64KeySource<'_,K>>()),
        (1,s::<Result<Owner>>()),(1,s::<Owner>()),(1,s::<LoanBuffer<'_,u64>>()),(2,s::<Result<()>>()),
        (1,s::<&[u64]>()),(1,s::<Result<SourceTreeCandidateView<'_,'_,'_,K>>>()),
        (1,s::<SourceTreeCandidateView<'_,'_,'_,K>>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub const fn h_probe<K>() -> Option<u64> {
    sum(&[(1,s::<&U64KeySource<'_,K>>()),(1,s::<&SourceTreeCandidateView<'_,'_,'_,K>>()),
        (1,s::<Result<()>>()),(1,s::<usize>()),(1,s::<bool>()),(1,s::<Result<u64>>()),
        (2,s::<u64>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub const fn primitive<K>() -> Option<u64> {
    match u64_schema_support_costs::<K,K>() {
        Some(s) => maximum(&[Some(s.scalar),Some(s.layout),Some(s.loan)]),
        None => None,
    }
}
pub const fn query<K>() -> Option<u64> {
    match u64_schema_support_costs::<K,K>() { Some(s) => Some(s.two_buffer_cost_query), None => None }
}
pub const fn outer<K>() -> Option<u64> {
    sum(&[(1,h_out()),(1,h_run::<K>()),
        (1,maximum(&[sum(&[(1,h_copy_loop()),(1,h_copy_step())]),h_probe::<K>()]))])
}
