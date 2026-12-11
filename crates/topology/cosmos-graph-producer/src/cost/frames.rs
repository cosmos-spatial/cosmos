//! 每个 H 保留完整参数、具名局部、完整返回及实际传播 Error。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_graph_schema::{DirectedGraphSource, DirectedTopologyCsrLayout, VertexKind, EdgeKind};
use cosmos_index::{Domain, Position};
use cosmos_memory::LoanBuffer;
use super::arithmetic::{size as s,sum};

type Source = DirectedGraphSource<'static>;
type Layout = DirectedTopologyCsrLayout;
type M = &'static mut [u64];
type P5 = (M,M,M,M,M);
type V = Domain<VertexKind>;
type E = Domain<EdgeKind>;
type VP = Position<'static,VertexKind>;
type EP = Position<'static,EdgeKind>;

pub(super) const fn observe() -> Option<u64> {
    sum(&[(1,s::<CancellationToken<'_>>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(super) const fn read64() -> Option<u64> {
    sum(&[(1,s::<&[u64]>()),(1,s::<usize>()),(1,s::<Option<&u64>>()),(1,s::<u64>()),(1,s::<Error>()),(1,s::<Result<u64>>())])
}
pub(super) const fn slot() -> Option<u64> {
    sum(&[(1,s::<M>()),(1,s::<usize>()),(1,s::<Option<&mut u64>>()),(1,s::<&mut u64>()),
        (1,s::<Error>()),(1,s::<Result<&mut u64>>())])
}
pub(super) const fn write64() -> Option<u64> {
    sum(&[(1,s::<M>()),(1,s::<usize>()),(1,s::<u64>()),(1,s::<Result<&mut u64>>()),
        (1,s::<&mut u64>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(super) const fn to_u64() -> Option<u64> {
    sum(&[(1,s::<usize>()),(1,s::<Option<u64>>()),(1,s::<u64>()),(1,s::<Error>()),(1,s::<Result<u64>>())])
}
pub(super) const fn to_usize() -> Option<u64> {
    sum(&[(1,s::<u64>()),(1,s::<Option<usize>>()),(1,s::<usize>()),(1,s::<Error>()),(1,s::<Result<usize>>())])
}
pub(super) const fn add64() -> Option<u64> {
    sum(&[(3,s::<u64>()),(1,s::<Option<u64>>()),(1,s::<Error>()),(1,s::<Result<u64>>())])
}
pub(super) const fn build() -> Option<u64> {
    sum(&[(1,s::<&Source>()),(1,s::<&mut LoanBuffer<'_,u64>>()),(1,s::<CancellationToken<'_>>()),
        (2,s::<Result<()>>()),(1,s::<&V>()),(1,s::<&E>()),(2,s::<u64>()),(1,s::<Result<Layout>>()),
        (1,s::<Layout>()),(2,s::<usize>()),(1,s::<bool>()),(1,s::<M>()),(1,s::<Result<P5>>()),
        (1,s::<P5>()),(5,s::<M>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(super) const fn copy_loop() -> Option<u64> {
    sum(&[(1,s::<&Source>()),(3,s::<M>()),(1,s::<CancellationToken<'_>>()),(1,s::<usize>()),
        (1,s::<Result<bool>>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(super) const fn prefix_loop() -> Option<u64> {
    sum(&[(1,s::<M>()),(2,s::<u64>()),(1,s::<CancellationToken<'_>>()),(1,s::<usize>()),
        (1,s::<Result<bool>>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(super) const fn reverse_loop() -> Option<u64> {
    sum(&[(1,s::<&[u64]>()),(2,s::<M>()),(1,s::<CancellationToken<'_>>()),(1,s::<usize>()),
        (1,s::<Result<bool>>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(super) const fn restore_loop() -> Option<u64> {
    sum(&[(1,s::<M>()),(1,s::<u64>()),(1,s::<CancellationToken<'_>>()),(1,s::<usize>()),
        (1,s::<Result<bool>>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(super) const fn copy_step() -> Option<u64> {
    sum(&[(1,s::<&Source>()),(3,s::<M>()),(1,s::<&mut usize>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<Result<()>>()),(7,s::<usize>()),(4,s::<bool>()),(1,s::<&E>()),(1,s::<Result<u64>>()),
        (5,s::<u64>()),(1,s::<Result<EP>>()),(1,s::<EP>()),(1,s::<Result<VP>>()),(2,s::<VP>()),
        (1,s::<Result<usize>>()),(3,s::<Result<&mut u64>>()),(3,s::<&mut u64>()),
        (1,s::<Error>()),(1,s::<Result<bool>>())])
}
pub(super) const fn prefix_step() -> Option<u64> {
    sum(&[(1,s::<M>()),(1,s::<u64>()),(1,s::<&mut usize>()),(1,s::<&mut u64>()),
        (1,s::<CancellationToken<'_>>()),(1,s::<Result<()>>()),(7,s::<usize>()),(4,s::<bool>()),
        (3,s::<u64>()),(1,s::<Result<u64>>()),(1,s::<Result<&mut u64>>()),(1,s::<&mut u64>()),
        (1,s::<Error>()),(1,s::<Result<bool>>())])
}
pub(super) const fn reverse_step() -> Option<u64> {
    sum(&[(1,s::<&[u64]>()),(2,s::<M>()),(1,s::<&mut usize>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<Result<()>>()),(10,s::<usize>()),(4,s::<bool>()),(1,s::<Result<u64>>()),
        (1,s::<Result<usize>>()),(4,s::<u64>()),(2,s::<Result<&mut u64>>()),(2,s::<&mut u64>()),
        (1,s::<Error>()),(1,s::<Result<bool>>())])
}
pub(super) const fn restore_step() -> Option<u64> {
    sum(&[(1,s::<M>()),(1,s::<u64>()),(1,s::<&mut usize>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<Result<()>>()),(7,s::<usize>()),(5,s::<bool>()),(1,s::<u64>()),
        (1,s::<Result<u64>>()),(1,s::<Result<&mut u64>>()),(1,s::<&mut u64>()),
        (1,s::<Error>()),(1,s::<Result<bool>>())])
}
pub(super) const fn get_mut() -> Option<u64> {
    sum(&[(1,s::<M>()),(1,s::<usize>()),(1,s::<Option<&mut u64>>())])
}
pub(super) const fn query() -> Option<u64> {
    sum(&[(2,s::<Error>()),(2,s::<Result<u64>>()),(1,s::<Option<u64>>()),(4,s::<u64>()),(1,s::<bool>())])
}
