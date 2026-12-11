//! 私有验证宿主的四个完整父帧；仅const描述，不增加生产API或费用查询包装。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_graph_schema::{DirectedGraphSource, VertexKind, VertexU64PropertyView, PartialVertexU64PropertyView};
use cosmos_index::{Domain, Position};
use cosmos_runtime::{LedgerSnapshot, ResourceLedger};

pub type Outcome = (Result<()>, LedgerSnapshot);
type Source = DirectedGraphSource<'static>;
type Full = VertexU64PropertyView<'static, 'static, 'static>;
type Partial = PartialVertexU64PropertyView<'static, 'static, 'static, 'static>;
type D = Domain<VertexKind>;
type VP = Position<'static, VertexKind>;

const fn s<T>() -> Option<u64> {
    let bytes = core::mem::size_of::<T>();
    if usize::BITS > 64 && bytes > u64::MAX as usize { None } else { Some(bytes as u64) }
}

pub const fn sum(terms: &[(u64, Option<u64>)]) -> Option<u64> {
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

/// 串行子链仍须全部已知，非主导None不能被最大值掩盖；仅const。
pub const fn maximum(values: &[Option<u64>]) -> Option<u64> {
    let mut index = 0;
    let mut largest = 0;
    while index < values.len() {
        let value = match values[index] { Some(value) => value, None => return None };
        if value > largest { largest = value; }
        index += 1;
    }
    Some(largest)
}

pub const fn h_out() -> Option<u64> {
    sum(&[(22,s::<u64>()),(4,s::<&[u64]>()),(1,s::<&[u8]>()),(1,s::<CancellationToken<'_>>()),
        (7,s::<usize>()),(1,s::<bool>()),(1,s::<Option<u64>>()),(1,s::<Result<u64>>()),(2,s::<Error>()),
        (1,s::<Result<ResourceLedger>>()),(1,s::<ResourceLedger>()),(2,s::<Result<()>>()),
        (1,s::<LedgerSnapshot>()),(1,s::<Outcome>()),(1,s::<Result<Outcome>>())])
}
pub const fn h_run() -> Option<u64> {
    sum(&[(1,s::<u64>()),(4,s::<&[u64]>()),(1,s::<&[u8]>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<Result<Source>>()),(1,s::<Source>()),(1,s::<&Source>()),(1,s::<Result<Full>>()),(1,s::<Full>()),
        (1,s::<Result<Partial>>()),(1,s::<Partial>()),(1,s::<&Full>()),(1,s::<&Partial>()),
        (2,s::<Result<()>>()),(1,s::<Error>())])
}
pub const fn h_probe() -> Option<u64> {
    sum(&[(1,s::<&Source>()),(1,s::<&Full>()),(1,s::<&Partial>()),(2,s::<Result<()>>()),
        (3,s::<u64>()),(2,s::<bool>()),(1,s::<&D>()),(1,s::<Result<VP>>()),(1,s::<VP>()),
        (1,s::<Result<u64>>()),(1,s::<Result<Option<u64>>>()),(1,s::<Option<u64>>()),(1,s::<Error>())])
}
pub const fn h_size8() -> Option<u64> { s::<usize>() }
pub const fn outer() -> Option<u64> {
    sum(&[(1,h_out()),(1,h_run()),(1,h_probe()),(1,h_size8())])
}
