//! 单输入真实构造宿主的完整新帧，所有尺寸和聚合只在const使用。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_graph_schema::SourceTreeLayout;
use cosmos_index::{U64KeySource, u64_schema_support_costs};
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer};
use cosmos_runtime::{BudgetedBuffer, LedgerSnapshot, ResourceLedger};

pub type Outcome = (Result<()>,LedgerSnapshot);
type Bld = BudgetedBuffer<'static,u64,Building>;
type Frz = BudgetedBuffer<'static,u64,Frozen>;
type Failure = (Error,Bld);
type FreezeResult = core::result::Result<Frz,Failure>;

const fn s<T>() -> Option<u64> {
    let bytes = core::mem::size_of::<T>();
    if usize::BITS > 64 && bytes > u64::MAX as usize { None } else { Some(bytes as u64) }
}

/// 未知先传播，包括零倍未知；逐次乘加受检，const用O(N)/O(1)。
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

/// 实际primitive支持的串行峰值，非主导未知也拒绝；const用O(N)/O(1)。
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
    sum(&[(1,s::<&[u64]>()),(1,s::<CancellationToken<'_>>()),(15,s::<u64>()),(2,s::<usize>()),
        (1,s::<bool>()),(1,s::<Option<u64>>()),(1,s::<Result<u64>>()),(2,s::<Error>()),
        (1,s::<Result<SourceTreeLayout>>()),(1,s::<SourceTreeLayout>()),(1,s::<BufferLayout<u64>>()),
        (1,s::<Result<ResourceLedger>>()),(1,s::<ResourceLedger>()),(2,s::<Result<()>>()),
        (1,s::<LedgerSnapshot>()),(1,s::<Outcome>()),(1,s::<Result<Outcome>>())])
}
pub const fn h_run<K>() -> Option<u64> {
    sum(&[(1,s::<&[u64]>()),(1,s::<SourceTreeLayout>()),(1,s::<&ResourceLedger>()),
        (1,s::<CancellationToken<'_>>()),(1,s::<bool>()),(1,s::<Result<U64KeySource<'_,K>>>()),
        (1,s::<U64KeySource<'_,K>>()),(1,s::<BufferLayout<u64>>()),(1,s::<usize>()),
        (1,s::<Result<Bld>>()),(2,s::<Bld>()),(1,s::<LoanBuffer<'_,u64>>()),(2,s::<Result<()>>()),
        (1,s::<FreezeResult>()),(2,s::<Frz>()),(1,s::<Failure>()),(2,s::<Error>())])
}
pub const fn h_drop() -> Option<u64> { sum(&[(1,s::<Bld>()),(1,s::<()>() )]) }

pub const fn parent_from(out: Option<u64>, run: Option<u64>, drop_owner: Option<u64>) -> Option<u64> {
    sum(&[(1,out),(1,run),(1,drop_owner)])
}
pub const fn outer<K>() -> Option<u64> { parent_from(h_out(),h_run::<K>(),h_drop()) }
pub const fn primitive<K>() -> Option<u64> {
    match u64_schema_support_costs::<K,K>() {
        Some(support) => maximum(&[Some(support.scalar),Some(support.layout)]),
        None => None,
    }
}
pub const fn query<K>() -> Option<u64> {
    match u64_schema_support_costs::<K,K>() {
        Some(support) => Some(support.two_buffer_cost_query),
        None => None,
    }
}
