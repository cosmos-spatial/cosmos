//! 两个新宿主父帧；复用已存在复制/读取/观察/Building释放帧。
use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_graph_schema::SourceTreeLayout;
use cosmos_graph_checker::CheckedSourceTree;
use cosmos_index::{U64KeySource, u64_schema_support_costs};
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer};
use cosmos_runtime::{BudgetedBuffer, LedgerSnapshot, ResourceLedger};
pub use super::copy_cost::{sum, maximum};
pub type Outcome = (Result<()>, LedgerSnapshot);
type B64<'a> = BudgetedBuffer<'a,u64,Building>;
type F<'a> = BudgetedBuffer<'a,u64,Frozen>;
type B8<'a> = BudgetedBuffer<'a,u8,Building>;
type FR<'a> = core::result::Result<F<'a>,(Error,B64<'a>)>;
type CR<'s,'i,'l,K> = core::result::Result<CheckedSourceTree<'s,'i,'l,K>,(Error,F<'l>)>;
type X64 = BufferLayout<u64>;
type X8 = BufferLayout<u8>;
const fn s<T>() -> Option<u64> {
    let bytes = core::mem::size_of::<T>();
    if usize::BITS > 64 && bytes > u64::MAX as usize { None } else { Some(bytes as u64) }
}
pub const fn h_outer() -> Option<u64> {
    sum(&[(2,s::<&[u64]>()),(1,s::<u64>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<Result<()>>()),(1,s::<Error>()),(5,s::<usize>()),(1,s::<Option<u64>>()),
        (1,s::<Result<u64>>()),(21,s::<u64>()),(2,s::<bool>()),(1,s::<Result<SourceTreeLayout>>()),
        (1,s::<SourceTreeLayout>()),(1,s::<Result<X64>>()),(1,s::<X64>()),(1,s::<Result<usize>>()),
        (1,s::<Result<X8>>()),(1,s::<X8>()),(1,s::<&X64>()),(1,s::<&X8>()),
        (1,s::<Result<ResourceLedger>>()),(1,s::<ResourceLedger>()),(1,s::<&ResourceLedger>()),
        (2,s::<Result<()>>()),(1,s::<LedgerSnapshot>()),(1,s::<Outcome>()),(1,s::<Result<Outcome>>()),(1,s::<Error>())])
}
pub const fn h_run<K>() -> Option<u64> {
    sum(&[(2,s::<&[u64]>()),(1,s::<X64>()),(1,s::<X8>()),(1,s::<&ResourceLedger>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<Result<()>>()),(1,s::<Result<U64KeySource<'_,K>>>()),(1,s::<U64KeySource<'_,K>>()),
        (1,s::<Result<B64<'_>>>()),(1,s::<B64<'_>>()),(1,s::<&mut B64<'_>>()),(1,s::<LoanBuffer<'_,u64>>()),
        (1,s::<&mut LoanBuffer<'_,u64>>()),(1,s::<Result<()>>()),(1,s::<usize>()),(1,s::<FR<'_>>()),(2,s::<F<'_>>()),
        (1,s::<(Error,B64<'_>)>()),(1,s::<Error>()),(1,s::<B64<'_>>()),(1,s::<Result<B8<'_>>>()),(1,s::<B8<'_>>()),
        (1,s::<&U64KeySource<'_,K>>()),(1,s::<CR<'_,'_,'_,K>>()),(2,s::<CheckedSourceTree<'_,'_,'_,K>>()),
        (1,s::<(Error,F<'_>)>()),(1,s::<Error>()),(1,s::<F<'_>>()),(1,s::<&CheckedSourceTree<'_,'_,'_,K>>()),
        (1,s::<Result<&[u64]>>()),(1,s::<&[u64]>()),(1,s::<usize>()),(2,s::<bool>()),
        (1,s::<Result<u64>>()),(2,s::<u64>()),(1,s::<Result<()>>()),(1,s::<Error>())])
}
pub const fn parent_terms<K>() -> [(u64,Option<u64>);7] {
    [(1,h_outer()),(1,h_run::<K>()),(1,super::copy_cost::h_copy()),(1,super::copy_cost::h_copy_step()),
     (1,super::copy_cost::h_read()),(1,super::copy_cost::h_observe()),(1,super::copy_cost::h_drop_building())]
}
pub const fn parent<K>() -> Option<u64> { sum(&parent_terms::<K>()) }
pub const fn helper<K>() -> Option<u64> {
    match u64_schema_support_costs::<K,K>() {
        Some(support) => maximum(&[Some(support.scalar),Some(support.layout),Some(support.loan)]),
        None => None,
    }
}
