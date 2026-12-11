//! 验证宿主新增完整父帧；只在 const 读取支持记录，不复制底层私有公式。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_graph_schema::{DirectedGraphSource, TopologyCsrCandidateView, VertexKind, EdgeKind};
use cosmos_index::u64_schema_support_costs;
use cosmos_memory::{BufferLayout, Building, LoanBuffer};
use cosmos_runtime::{BudgetedBuffer, LedgerSnapshot, ResourceLedger};

pub type Outcome = (Result<()>, LedgerSnapshot);
type Source = DirectedGraphSource<'static>;
type View = TopologyCsrCandidateView<'static, 'static, 'static>;
type Allocation = BufferLayout<u64>;
type Owner = BudgetedBuffer<'static, u64, Building>;

const fn size<T>() -> Option<u64> {
    let bytes = core::mem::size_of::<T>();
    if usize::BITS > 64 && bytes > u64::MAX as usize { None } else { Some(bytes as u64) }
}

/// const 受检线性组合，未知先于乘法传播；O(N) 时间/O(1) 额外空间。
pub const fn sum(terms: &[(u64,Option<u64>)]) -> Option<u64> {
    let mut index = 0;
    let mut total = 0_u64;
    while index < terms.len() {
        let value = match terms[index].1 { Some(value) => value, None => return None };
        let term = match value.checked_mul(terms[index].0) { Some(value) => value, None => return None };
        total = match total.checked_add(term) { Some(value) => value, None => return None };
        index += 1;
    }
    Some(total)
}

/// const 串行峰值；未知子链不因非主导而被吞掉。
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

pub const fn h_out() -> Option<u64> {
    sum(&[(20,size::<u64>()),(4,size::<usize>()),(1,size::<bool>()),(3,size::<&[u64]>()),
        (1,size::<CancellationToken<'_>>()),(1,size::<Option<u64>>()),(1,size::<Result<u64>>()),
        (2,size::<Error>()),(1,size::<Result<Allocation>>()),(1,size::<Allocation>()),
        (1,size::<Result<ResourceLedger>>()),(1,size::<ResourceLedger>()),(2,size::<Result<()>>()),
        (1,size::<LedgerSnapshot>()),(1,size::<Outcome>()),(1,size::<Result<Outcome>>())])
}

pub const fn h_run() -> Option<u64> {
    sum(&[(1,size::<u64>()),(3,size::<&[u64]>()),(1,size::<Allocation>()),(1,size::<&ResourceLedger>()),
        (1,size::<CancellationToken<'_>>()),(1,size::<Result<Source>>()),(1,size::<Source>()),
        (1,size::<Result<Owner>>()),(1,size::<Owner>()),(1,size::<LoanBuffer<'_,u64>>()),
        (2,size::<Result<()>>()),(1,size::<&[u64]>()),(1,size::<Result<View>>()),(1,size::<View>()),
        (1,size::<Error>()),(1,size::<Result<()>>())])
}

pub const fn h_copy_loop() -> Option<u64> {
    sum(&[(1,size::<&[u64]>()),(1,size::<&mut LoanBuffer<'_,u64>>()),(1,size::<CancellationToken<'_>>()),
        (1,size::<Result<bool>>()),(1,size::<bool>()),(1,size::<Error>()),(1,size::<Result<()>>())])
}

pub const fn h_copy_step() -> Option<u64> {
    sum(&[(1,size::<&[u64]>()),(1,size::<&mut LoanBuffer<'_,u64>>()),(1,size::<CancellationToken<'_>>()),
        (5,size::<usize>()),(5,size::<bool>()),(1,size::<Option<&u64>>()),(1,size::<u64>()),
        (1,size::<Result<()>>()),(1,size::<Error>()),(1,size::<Result<bool>>())])
}

pub const fn h_probe() -> Option<u64> {
    sum(&[(1,size::<&Source>()),(1,size::<&View>()),(1,size::<Result<()>>()),(1,size::<Result<u64>>()),
        (1,size::<u64>()),(1,size::<Error>()),(1,size::<Result<()>>())])
}

pub const fn outer_from(out: Option<u64>, run: Option<u64>, copy_loop: Option<u64>, copy_step: Option<u64>, probe: Option<u64>) -> Option<u64> {
    sum(&[(1,out),(1,run),(1,maximum(&[sum(&[(1,copy_loop),(1,copy_step)]),probe]))])
}

pub const HOST_K: Option<u64> = match u64_schema_support_costs::<VertexKind,EdgeKind>() {
    Some(support) => maximum(&[Some(support.scalar),Some(support.layout),Some(support.loan)]),
    None => None,
};
pub const HOST_Q: Option<u64> = match u64_schema_support_costs::<VertexKind,EdgeKind>() {
    Some(support) => Some(support.two_buffer_cost_query),
    None => None,
};
pub const HOST_C_OUTER: Option<u64> = outer_from(h_out(),h_run(),h_copy_loop(),h_copy_step(),h_probe());
