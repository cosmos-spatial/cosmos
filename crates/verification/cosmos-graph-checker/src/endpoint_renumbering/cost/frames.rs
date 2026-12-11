//! 五个完整生产父，逐项实取参数、局部、返回和传播Error；不依NLL减槽。
use cosmos_foundation::{CancellationToken as T, Error, Result as R};
use cosmos_graph_schema::{DirectedGraphSource as S, VertexKind as V, EdgeKind as E};
use cosmos_index::{Domain as D, Position as P, PermutationView as M};
use super::arithmetic::{size as s, sum};

pub(super) const fn entry() -> Option<u64> {
    sum(&[(2,s::<&S<'_>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),
        (1,s::<T<'_>>()),(2,s::<&D<V>>()),(2,s::<&D<E>>()),(2,s::<u64>()),
        (1,s::<&mut u64>()),(2,s::<R<()>>()),(1,s::<R<bool>>()),(1,s::<bool>()),(1,s::<Error>())])
}
pub(super) const fn step() -> Option<u64> {
    sum(&[(2,s::<&S<'_>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),
        (1,s::<T<'_>>()),(1,s::<&mut u64>()),(5,s::<u64>()),(4,s::<bool>()),
        (1,s::<R<()>>()),(1,s::<Error>()),(1,s::<R<bool>>())])
}
pub(super) const fn edge() -> Option<u64> {
    sum(&[(2,s::<&S<'_>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),
        (1,s::<u64>()),(1,s::<&D<E>>()),(1,s::<&D<V>>()),(2,s::<R<P<'_,E>>>()),
        (2,s::<P<'_,E>>()),(6,s::<R<P<'_,V>>>()),(6,s::<P<'_,V>>()),(3,s::<R<()>>()),(1,s::<Error>())])
}
pub(super) const fn compare() -> Option<u64> {
    sum(&[(1,s::<&D<V>>()),(2,s::<P<'_,V>>()),(2,s::<R<u64>>()),(2,s::<u64>()),
        (1,s::<bool>()),(1,s::<Error>()),(1,s::<R<()>>())])
}
pub(crate) const fn query() -> Option<u64> {
    sum(&[(2,s::<Error>()),(2,s::<R<u64>>()),(4,s::<u64>()),(1,s::<Option<u64>>()),(1,s::<bool>())])
}
