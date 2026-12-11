//! 具名宿主全部参数、分支局部和返回，const 求值；不复制底层业务式。
use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_graph_schema::{DirectedGraphSource, DirectedTopologyCsrLayout};
use cosmos_graph_checker::{PreparedDirectedTopology, DirectedTopologyResult};
use cosmos_memory::{BufferLayout, SharedControlLayout};
use cosmos_runtime::{ResourceLedger, LedgerSnapshot};

pub type Outcome = (Result<DirectedTopologyResult>, LedgerSnapshot);
type Src = DirectedGraphSource<'static>;
type L = DirectedTopologyCsrLayout;
type P = PreparedDirectedTopology<'static>;
type G = DirectedTopologyResult;
type GFR = core::result::Result<G,(Error,P)>;
const fn size<T>() -> Option<u64> {
    let bytes = core::mem::size_of::<T>();
    if usize::BITS > 64 && bytes > u64::MAX as usize { None } else { Some(bytes as u64) }
}
/// 固定 N 项 O(N)/O(1)，未知先传播，受检乘加，不把零倍未知抹掉。
pub const fn sum(terms: &[(u64,Option<u64>)]) -> Option<u64> {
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
pub const fn host() -> Option<u64> {
    sum(&[(2,size::<u64>()),(2,size::<&[u64]>()),(1,size::<CancellationToken<'_>>()),
        (1,size::<Result<()>>()),(1,size::<Error>()),(3,size::<usize>()),
        (1,size::<Option<u64>>()),(1,size::<Result<u64>>()),(14,size::<u64>()),
        (1,size::<Result<Src>>()),(1,size::<Src>()),(1,size::<&Src>()),
        (1,size::<Result<L>>()),(1,size::<L>()),(1,size::<&L>()),
        (1,size::<BufferLayout<u64>>()),(1,size::<&BufferLayout<u64>>()),
        (1,size::<Result<SharedControlLayout<u64>>>()),(1,size::<SharedControlLayout<u64>>()),
        (1,size::<&SharedControlLayout<u64>>()),(1,size::<Result<ResourceLedger>>()),
        (1,size::<ResourceLedger>()),(1,size::<&ResourceLedger>()),
        (1,size::<Result<P>>()),(1,size::<P>()),(1,size::<GFR>()),(1,size::<G>()),
        (1,size::<(Error,P)>()),(2,size::<Error>()),(1,size::<P>()),
        (1,size::<Result<G>>()),(1,size::<&Result<G>>()),(1,size::<Result<()>>()),
        (1,size::<LedgerSnapshot>()),(1,size::<Outcome>()),(1,size::<Result<Outcome>>()),(1,size::<Error>())])
}
pub const fn observe() -> Option<u64> {
    sum(&[(1,size::<CancellationToken<'_>>()),(1,size::<bool>()),(1,size::<Error>()),(1,size::<Result<()>>())])
}
pub const fn drop_source() -> Option<u64> { sum(&[(1,size::<Src>()),(1,size::<()>())]) }
pub const fn parent_terms() -> [(u64,Option<u64>);3] {
    [(1,host()),(1,observe()),(1,drop_source())]
}
pub const HOST_PARENT: Option<u64> = sum(&parent_terms());
