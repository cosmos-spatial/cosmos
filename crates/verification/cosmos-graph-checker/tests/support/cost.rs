//! 验证宿主的完整父帧；只在 const 取得具名共享投影，不复制底层公式。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_graph_schema::{DirectedGraphSource, VertexKind, EdgeKind};
use cosmos_graph_checker::CheckedDirectedTopology;
use cosmos_index::u64_schema_support_costs;
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer};
use cosmos_runtime::{BudgetedBuffer, LedgerSnapshot, ResourceLedger};

pub type Outcome = (Result<()>, LedgerSnapshot);
type Src = DirectedGraphSource<'static>;
type Bld = BudgetedBuffer<'static, u64, Building>;
type F = BudgetedBuffer<'static, u64, Frozen>;
type Ck = CheckedDirectedTopology<'static, 'static, 'static>;
type CR = core::result::Result<Ck, (Error, F)>;
type FR = core::result::Result<F, (Error, Bld)>;
type Allocation = BufferLayout<u64>;

const fn size<T>() -> Option<u64> {
    let bytes = core::mem::size_of::<T>();
    if usize::BITS > 64 && bytes > u64::MAX as usize { None } else { Some(bytes as u64) }
}
/// const O(N)/O(1)；未知先传播，受检乘加，不把零倍未知抹掉。
pub const fn sum(terms: &[(u64, Option<u64>)]) -> Option<u64> {
    let mut index = 0;
    let mut total = 0u64;
    while index < terms.len() {
        let value = match terms[index].1 { Some(value) => value, None => return None };
        let term = match value.checked_mul(terms[index].0) { Some(value) => value, None => return None };
        total = match total.checked_add(term) { Some(value) => value, None => return None };
        index += 1;
    }
    Some(total)
}
/// const O(N)/O(1) 串行峰值，非主导未知也拒绝整个组合。
pub const fn maximum(terms: &[Option<u64>]) -> Option<u64> {
    let mut index = 0;
    let mut peak = 0;
    while index < terms.len() {
        let value = match terms[index] { Some(value) => value, None => return None };
        if value > peak { peak = value; }
        index += 1;
    }
    Some(peak)
}
pub const fn h_outer() -> Option<u64> {
    sum(&[(2,size::<u64>()),(3,size::<&[u64]>()),(1,size::<CancellationToken<'_>>()),
        (1,size::<Result<()>>()),(2,size::<Error>()),(4,size::<usize>()),(1,size::<Option<u64>>()),
        (1,size::<Result<u64>>()),(16,size::<u64>()),(1,size::<Result<Allocation>>()),(1,size::<Allocation>()),
        (1,size::<&Allocation>()),(1,size::<bool>()),(1,size::<Result<ResourceLedger>>()),(1,size::<ResourceLedger>()),
        (1,size::<&ResourceLedger>()),(2,size::<Result<()>>()),(1,size::<LedgerSnapshot>()),
        (1,size::<Outcome>()),(1,size::<Result<Outcome>>())])
}
pub const fn h_run() -> Option<u64> {
    sum(&[(1,size::<u64>()),(3,size::<&[u64]>()),(1,size::<Allocation>()),(1,size::<&ResourceLedger>()),
        (1,size::<CancellationToken<'_>>()),(1,size::<Result<Src>>()),(1,size::<Src>()),(1,size::<Result<Bld>>()),
        (1,size::<Bld>()),(1,size::<&mut Bld>()),(1,size::<LoanBuffer<'_,u64>>()),(1,size::<&mut LoanBuffer<'_,u64>>()),
        (1,size::<Result<()>>()),(1,size::<usize>()),(1,size::<FR>()),(2,size::<F>()),(1,size::<(Error,Bld)>()),
        (1,size::<Error>()),(1,size::<Bld>()),(1,size::<&Src>()),(1,size::<CR>()),(2,size::<Ck>()),
        (1,size::<(Error,F)>()),(1,size::<Error>()),(1,size::<F>()),(1,size::<&Ck>()),
        (1,size::<Result<&[u64]>>()),(1,size::<&[u64]>()),(1,size::<Result<u64>>()),(1,size::<u64>()),
        (1,size::<bool>()),(1,size::<Error>()),(1,size::<Result<()>>())])
}
pub const fn h_copy() -> Option<u64> {
    sum(&[(1,size::<&[u64]>()),(1,size::<&mut LoanBuffer<'_,u64>>()),(1,size::<CancellationToken<'_>>()),
        (1,size::<usize>()),(1,size::<&mut usize>()),(1,size::<&mut LoanBuffer<'_,u64>>()),
        (1,size::<Result<bool>>()),(1,size::<bool>()),(1,size::<Error>()),(1,size::<Result<()>>())])
}
pub const fn h_copy_step() -> Option<u64> {
    sum(&[(1,size::<&[u64]>()),(1,size::<&mut LoanBuffer<'_,u64>>()),(1,size::<&mut usize>()),
        (1,size::<CancellationToken<'_>>()),(2,size::<Result<()>>()),(5,size::<usize>()),(4,size::<bool>()),
        (1,size::<Result<u64>>()),(1,size::<u64>()),(1,size::<&mut LoanBuffer<'_,u64>>()),
        (1,size::<Error>()),(1,size::<Result<bool>>())])
}
pub const fn h_read() -> Option<u64> {
    sum(&[(1,size::<&[u64]>()),(1,size::<usize>()),(1,size::<Option<&u64>>()),(1,size::<u64>()),
        (1,size::<Error>()),(1,size::<Result<u64>>())])
}
pub const fn h_observe() -> Option<u64> {
    sum(&[(1,size::<CancellationToken<'_>>()),(1,size::<bool>()),(1,size::<Error>()),(1,size::<Result<()>>())])
}
pub const fn h_drop_building() -> Option<u64> { sum(&[(1,size::<Bld>()),(1,size::<()>())]) }
pub const fn parent_terms() -> [(u64, Option<u64>); 7] {
    [(1,h_outer()),(1,h_run()),(1,h_copy()),(1,h_copy_step()),(1,h_read()),(1,h_observe()),(1,h_drop_building())]
}
pub const HOST_PARENT: Option<u64> = sum(&parent_terms());
pub const HOST_K: Option<u64> = match u64_schema_support_costs::<VertexKind,EdgeKind>() {
    Some(support) => maximum(&[Some(support.scalar),Some(support.layout),Some(support.loan)]),
    None => None,
};
