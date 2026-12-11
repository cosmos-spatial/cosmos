//! 批准的完整参数、分支局部、tuple、返回及传播 Error；保守同计。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_graph_schema::DirectedGraphSource;
use cosmos_memory::{Frozen, SharedBuffer};
use cosmos_runtime::{BudgetedBuffer, PreparedResult};
use super::super::{CheckedDirectedTopology, PreparedDirectedTopology, DirectedTopologyResult};
use super::arithmetic::{size as s, sum};
type Src = DirectedGraphSource<'static>;
type F = BudgetedBuffer<'static,u64,Frozen>;
type Ck = CheckedDirectedTopology<'static,'static,'static>;
type RP = PreparedResult<'static,u64>;
type P = PreparedDirectedTopology<'static>;
type G = DirectedTopologyResult;
type S = SharedBuffer<u64>;
type RPR = core::result::Result<RP,(Error,F)>;
type APR = core::result::Result<P,(Error,Ck)>;
type RFR = core::result::Result<S,(Error,RP)>;
type GFR = core::result::Result<G,(Error,P)>;

pub(super) const fn prepare() -> Option<u64> {
    sum(&[(1,s::<Ck>()),(1,s::<&Src>()),(2,s::<*const Src>()),(1,s::<bool>()),
        (1,s::<Error>()),(1,s::<(Error,Ck)>()),(1,s::<&Src>()),(1,s::<F>()),(1,s::<RPR>()),
        (1,s::<RP>()),(1,s::<P>()),(1,s::<(Error,F)>()),(1,s::<Error>()),(1,s::<F>()),
        (1,s::<Ck>()),(1,s::<(Error,Ck)>()),(1,s::<APR>()),(1,s::<Error>())])
}
pub(super) const fn finish() -> Option<u64> {
    sum(&[(1,s::<P>()),(1,s::<CancellationToken<'_>>()),(1,s::<Result<()>>()),
        (1,s::<Error>()),(1,s::<(Error,P)>()),(1,s::<RP>()),(1,s::<RFR>()),
        (1,s::<S>()),(1,s::<G>()),(1,s::<(Error,RP)>()),(1,s::<Error>()),
        (1,s::<RP>()),(1,s::<P>()),(1,s::<(Error,P)>()),(1,s::<GFR>()),(1,s::<Error>())])
}
pub(super) const fn packed() -> Option<u64> {
    sum(&[(1,s::<&G>()),(1,s::<&S>()),(2,s::<&[u64]>())])
}
pub(super) const fn observe() -> Option<u64> {
    sum(&[(1,s::<CancellationToken<'_>>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(super) const fn query() -> Option<u64> {
    sum(&[(2,s::<Error>()),(2,s::<Result<u64>>()),(4,s::<u64>()),(1,s::<Option<u64>>()),(1,s::<bool>())])
}
pub(super) const fn drop_checked() -> Option<u64> { sum(&[(1,s::<Ck>()),(1,s::<()>())]) }
pub(super) const fn drop_prepared() -> Option<u64> { sum(&[(1,s::<P>()),(1,s::<()>())]) }
pub(super) const fn drop_result() -> Option<u64> { sum(&[(1,s::<G>()),(1,s::<()>())]) }
pub(super) const fn pointer() -> Option<u64> { sum(&[(2,s::<*const Src>()),(1,s::<bool>())]) }
pub(super) const fn parent_terms() -> [(u64,Option<u64>);8] {
    [(1,prepare()),(1,finish()),(1,packed()),(1,observe()),(1,query()),
        (1,drop_checked()),(1,drop_prepared()),(1,drop_result())]
}
