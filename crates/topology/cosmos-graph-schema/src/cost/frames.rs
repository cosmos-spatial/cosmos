//! 每项完整 H：参数、命名局部、完整返回及传播 Error；不以字段和代聚合。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_index::{Domain, Position};
use cosmos_memory::BufferLayout;
use crate::{DirectedGraphSource, DirectedTopologyCsrLayout, TopologyCsrCandidateView, VertexKind, EdgeKind};
use super::arithmetic::{size as s, sum};

type Source = DirectedGraphSource<'static>;
type Layout = DirectedTopologyCsrLayout;
type View = TopologyCsrCandidateView<'static, 'static, 'static>;
type V = Domain<VertexKind>;
type E = Domain<EdgeKind>;
type VP = Position<'static, VertexKind>;
type EP = Position<'static, EdgeKind>;
type Allocation = BufferLayout<u64>;
type M = &'static mut [u64];
type P2 = (M, M);
type P5 = (M, M, M, M, M);

pub(super) const fn observe() -> Option<u64> {
    sum(&[(1,s::<CancellationToken<'_>>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(crate) const fn read64() -> Option<u64> {
    sum(&[(1,s::<&[u64]>()),(1,s::<usize>()),(1,s::<Option<&u64>>()),(1,s::<u64>()),(1,s::<Error>()),(1,s::<Result<u64>>())])
}
pub(super) const fn to_u64() -> Option<u64> {
    sum(&[(1,s::<usize>()),(1,s::<Option<u64>>()),(1,s::<u64>()),(1,s::<Error>()),(1,s::<Result<u64>>())])
}
pub(crate) const fn to_usize() -> Option<u64> {
    sum(&[(1,s::<u64>()),(1,s::<Option<usize>>()),(1,s::<usize>()),(1,s::<Error>()),(1,s::<Result<usize>>())])
}
pub(crate) const fn add64() -> Option<u64> {
    sum(&[(3,s::<u64>()),(1,s::<Option<u64>>()),(1,s::<Error>()),(1,s::<Result<u64>>())])
}
pub(super) const fn vertex_domain() -> Option<u64> { sum(&[(1,s::<&Source>()),(1,s::<&V>())]) }
pub(super) const fn edge_domain() -> Option<u64> { sum(&[(1,s::<&Source>()),(1,s::<&E>())]) }
pub(super) const fn source_new() -> Option<u64> {
    sum(&[(2,s::<u64>()),(2,s::<&[u64]>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<Result<()>>()),(3,s::<usize>()),(2,s::<bool>()),(1,s::<Result<u64>>()),
        (1,s::<Result<bool>>()),(1,s::<V>()),(1,s::<E>()),(1,s::<Source>()),
        (1,s::<Error>()),(1,s::<Result<Source>>())])
}
pub(super) const fn source_step() -> Option<u64> {
    sum(&[(3,s::<u64>()),(2,s::<&[u64]>()),(1,s::<&mut usize>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<Result<()>>()),(5,s::<usize>()),(4,s::<bool>()),(1,s::<Result<u64>>()),
        (1,s::<Error>()),(1,s::<Result<bool>>())])
}
pub(super) const fn source_endpoint() -> Option<u64> {
    sum(&[(1,s::<&Source>()),(1,s::<EP>()),(1,s::<Result<u64>>()),(2,s::<u64>()),
        (1,s::<Result<usize>>()),(1,s::<usize>()),(1,s::<Error>()),(1,s::<Result<VP>>())])
}
pub(super) const fn layout_new() -> Option<u64> {
    sum(&[(7,s::<u64>()),(1,s::<Result<u64>>()),(1,s::<Result<Allocation>>()),(1,s::<Allocation>()),
        (1,s::<Result<usize>>()),(3,s::<usize>()),(1,s::<Layout>()),(1,s::<Error>()),(1,s::<Result<Layout>>())])
}
pub(super) const fn layout_count() -> Option<u64> { sum(&[(1,s::<&Layout>()),(1,s::<usize>())]) }
pub(super) const fn layout_allocation() -> Option<u64> { sum(&[(1,s::<&Layout>()),(1,s::<Allocation>())]) }
pub(super) const fn checked_split() -> Option<u64> {
    sum(&[(1,s::<M>()),(1,s::<usize>()),(1,s::<Option<P2>>())])
}
pub(super) const fn layout_split() -> Option<u64> {
    sum(&[(1,s::<&Layout>()),(1,s::<M>()),(2,s::<usize>()),(1,s::<bool>()),
        (4,s::<Option<P2>>()),(4,s::<P2>()),(8,s::<M>()),(1,s::<P5>()),
        (1,s::<Error>()),(1,s::<Result<P5>>())])
}
pub(super) const fn view_new() -> Option<u64> {
    sum(&[(1,s::<&Source>()),(1,s::<&[u64]>()),(1,s::<CancellationToken<'_>>()),(1,s::<Result<()>>()),
        (1,s::<&V>()),(1,s::<&E>()),(4,s::<u64>()),(1,s::<Result<Layout>>()),(1,s::<Layout>()),
        (2,s::<usize>()),(1,s::<bool>()),(1,s::<Result<u64>>()),(1,s::<View>()),(1,s::<Error>()),(1,s::<Result<View>>())])
}
pub(super) const fn source_ptr_eq() -> Option<u64> { sum(&[(2,s::<*const Source>()),(1,s::<bool>())]) }
pub(super) const fn check_source() -> Option<u64> {
    sum(&[(1,s::<&View>()),(1,s::<&Source>()),(2,s::<*const Source>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(super) const fn read_edge() -> Option<u64> {
    sum(&[(1,s::<&View>()),(1,s::<EP>()),(3,s::<usize>()),(1,s::<&E>()),
        (2,s::<Result<u64>>()),(1,s::<u64>()),(1,s::<Result<usize>>()),(1,s::<Error>())])
}
pub(super) const fn edge_value() -> Option<u64> {
    sum(&[(1,s::<&View>()),(1,s::<EP>()),(1,s::<usize>()),(1,s::<Result<u64>>())])
}
pub(super) const fn offset_value() -> Option<u64> {
    sum(&[(1,s::<&View>()),(2,s::<u64>()),(1,s::<&V>()),(1,s::<bool>()),
        (1,s::<Result<usize>>()),(2,s::<usize>()),(1,s::<Error>()),(1,s::<Result<u64>>())])
}
pub(super) const fn out_edge_value() -> Option<u64> {
    sum(&[(1,s::<&View>()),(2,s::<u64>()),(1,s::<&E>()),(1,s::<bool>()),
        (1,s::<Result<usize>>()),(2,s::<usize>()),(1,s::<Error>()),(1,s::<Result<u64>>())])
}
pub(crate) const fn query() -> Option<u64> {
    sum(&[(1,s::<Option<u64>>()),(1,s::<u64>()),(1,s::<Error>()),(1,s::<Result<u64>>())])
}
