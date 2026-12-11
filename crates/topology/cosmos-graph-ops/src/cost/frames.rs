//! worker、query 和 Building drop 的全部完整槽；分支不靠优化复用。
use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_graph_schema::{DirectedGraphSource, DirectedTopologyCsrLayout};
use cosmos_graph_checker::{CheckedDirectedTopology, PreparedDirectedTopology};
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};
use super::arithmetic::{size as s, sum};
type Src = DirectedGraphSource<'static>;
type L = DirectedTopologyCsrLayout;
type B = BudgetedBuffer<'static,u64,Building>;
type F = BudgetedBuffer<'static,u64,Frozen>;
type Ck = CheckedDirectedTopology<'static,'static,'static>;
type P = PreparedDirectedTopology<'static>;
type FR = core::result::Result<F,(Error,B)>;
type CR = core::result::Result<Ck,(Error,F)>;
type APR = core::result::Result<P,(Error,Ck)>;
pub(super) const fn worker() -> Option<u64> {
    sum(&[(1,s::<&Src>()),(1,s::<L>()),(1,s::<&ResourceLedger>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<&L>()),(1,s::<BufferLayout<u64>>()),(1,s::<usize>()),(1,s::<Result<B>>()),(1,s::<B>()),
        (1,s::<&mut B>()),(1,s::<LoanBuffer<'_,u64>>()),(1,s::<&mut LoanBuffer<'_,u64>>()),(1,s::<Result<()>>()),
        (1,s::<FR>()),(2,s::<F>()),(1,s::<(Error,B)>()),(1,s::<Error>()),(1,s::<B>()),
        (1,s::<CR>()),(2,s::<Ck>()),(1,s::<(Error,F)>()),(1,s::<Error>()),(1,s::<F>()),
        (1,s::<APR>()),(1,s::<P>()),(1,s::<(Error,Ck)>()),(1,s::<Error>()),(1,s::<Ck>()),
        (1,s::<Result<P>>()),(1,s::<Error>())])
}
pub(super) const fn query() -> Option<u64> {
    sum(&[(2,s::<Error>()),(2,s::<Result<u64>>()),(6,s::<u64>()),(1,s::<Option<u64>>()),(1,s::<bool>())])
}
pub(super) const fn drop_building() -> Option<u64> { sum(&[(1,s::<B>()),(1,s::<()>())]) }
pub(super) const fn parent_terms() -> [(u64,Option<u64>);3] {
    [(1,worker()),(1,query()),(1,drop_building())]
}
