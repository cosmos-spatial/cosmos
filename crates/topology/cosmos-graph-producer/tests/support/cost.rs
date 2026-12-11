//! 真实单 owner 验证宿主的完整父帧；仅 const 合成，不复制底层私有公式。

use cosmos_foundation::{CancellationToken,Error,Result};
use cosmos_graph_schema::{DirectedGraphSource,DirectedTopologyCsrLayout,VertexKind,EdgeKind};
use cosmos_index::u64_schema_support_costs;
use cosmos_memory::{BufferLayout,Building,Frozen,LoanBuffer};
use cosmos_runtime::{BudgetedBuffer,LedgerSnapshot,ResourceLedger};

pub type Outcome = (Result<()>,LedgerSnapshot);
type Source = DirectedGraphSource<'static>;
type Layout = DirectedTopologyCsrLayout;
type Bld = BudgetedBuffer<'static,u64,Building>;
type Frz = BudgetedBuffer<'static,u64,Frozen>;
type Failure = (Error,Bld);
type FreezeResult = core::result::Result<Frz,Failure>;

const fn s<T>() -> Option<u64> {
    let bytes = core::mem::size_of::<T>();
    if usize::BITS > 64 && bytes > u64::MAX as usize { None } else { Some(bytes as u64) }
}
/// const 受检和；未知先于乘法传播，O(N)/O(1)。
pub const fn sum(terms: &[(u64,Option<u64>)]) -> Option<u64> {
    let mut index=0;
    let mut total=0_u64;
    while index<terms.len() {
        let value=match terms[index].1 { Some(value)=>value,None=>return None };
        let term=match value.checked_mul(terms[index].0) { Some(value)=>value,None=>return None };
        total=match total.checked_add(term) { Some(value)=>value,None=>return None };
        index+=1;
    }
    Some(total)
}
/// const 串行峰值；非主导未知也失败，O(N)/O(1)。
pub const fn maximum(terms: &[Option<u64>]) -> Option<u64> {
    let mut index=0;
    let mut peak=0;
    while index<terms.len() {
        let value=match terms[index] { Some(value)=>value,None=>return None };
        if value>peak { peak=value; }
        index+=1;
    }
    Some(peak)
}
pub const fn h_out() -> Option<u64> {
    sum(&[(18,s::<u64>()),(2,s::<&[u64]>()),(1,s::<CancellationToken<'_>>()),(3,s::<usize>()),
        (1,s::<Option<u64>>()),(1,s::<Result<u64>>()),(1,s::<bool>()),(2,s::<Error>()),
        (1,s::<Result<Layout>>()),(1,s::<Layout>()),(1,s::<BufferLayout<u64>>()),
        (1,s::<Result<ResourceLedger>>()),(1,s::<ResourceLedger>()),(2,s::<Result<()>>()),
        (1,s::<LedgerSnapshot>()),(1,s::<Outcome>()),(1,s::<Result<Outcome>>())])
}
pub const fn h_run() -> Option<u64> {
    sum(&[(1,s::<u64>()),(2,s::<&[u64]>()),(1,s::<Layout>()),(1,s::<&ResourceLedger>()),
        (1,s::<CancellationToken<'_>>()),(1,s::<Result<Source>>()),(1,s::<Source>()),
        (1,s::<BufferLayout<u64>>()),(1,s::<usize>()),(1,s::<Result<Bld>>()),(1,s::<Bld>()),
        (1,s::<LoanBuffer<'_,u64>>()),(1,s::<Result<()>>()),(1,s::<FreezeResult>()),
        (2,s::<Frz>()),(1,s::<Failure>()),(2,s::<Error>()),(1,s::<Bld>()),(1,s::<Result<()>>())])
}
pub const fn h_drop() -> Option<u64> { sum(&[(1,s::<Bld>()),(1,s::<()>() )]) }
pub const fn parent_from(out: Option<u64>, run: Option<u64>, drop_owner: Option<u64>) -> Option<u64> {
    sum(&[(1,out),(1,run),(1,drop_owner)])
}
pub const HOST_PARENT: Option<u64> = parent_from(h_out(),h_run(),h_drop());
pub const HOST_K: Option<u64> = match u64_schema_support_costs::<VertexKind,EdgeKind>() {
    Some(support)=>maximum(&[Some(support.scalar),Some(support.layout)]),None=>None,
};
pub const HOST_Q: Option<u64> = match u64_schema_support_costs::<VertexKind,EdgeKind>() {
    Some(support)=>Some(support.two_buffer_cost_query),None=>None,
};
