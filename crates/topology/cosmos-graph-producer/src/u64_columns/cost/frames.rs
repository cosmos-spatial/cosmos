//! 完整参数/具名局部/返回/传播Error逐父计量；所有组合只在const执行。
use cosmos_foundation::{CancellationToken as T,Error,Result as R};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,
VertexU64PropertyView as FV,PartialVertexU64PropertyView as PV,EdgeU64PropertyView as FE,PartialEdgeU64PropertyView as PE};
use cosmos_index::{Domain as D,Position as X,PermutationView as M};
use super::arithmetic::{size as s,sum};use cosmos_memory::LoanBuffer as L;
pub(super) const fn entry()->Option<u64>{sum(&[
(2,s::<&S<'_>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),
(1,s::<&FV<'_,'_,'_>>()),(1,s::<&PV<'_,'_,'_,'_>>()),(1,s::<&FE<'_,'_,'_>>()),(1,s::<&PE<'_,'_,'_,'_>>()),
(4,s::<&mut L<'_,u64>>()),(2,s::<&mut L<'_,u8>>()),(1,s::<T<'_>>()),(2,s::<&D<V>>()),(2,s::<&D<E>>()),
(2,s::<u64>()),(1,s::<R<usize>>()),(4,s::<usize>()),(1,s::<&mut usize>()),(2,s::<bool>()),(1,s::<R<bool>>()),(2,s::<R<()>>()),(1,s::<Error>())])}pub(super) const fn vertex_step()->Option<u64>{sum(&[
(1,s::<&D<V>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&FV<'_,'_,'_>>()),(1,s::<&PV<'_,'_,'_,'_>>()),
(2,s::<&mut L<'_,u64>>()),(1,s::<&mut L<'_,u8>>()),(6,s::<usize>()),(1,s::<&mut usize>()),(1,s::<T<'_>>()),(4,s::<bool>()),(1,s::<R<()>>()),(1,s::<R<bool>>()),(1,s::<Error>())])}
pub(super) const fn vertex_emit()->Option<u64>{sum(&[
(1,s::<&D<V>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&FV<'_,'_,'_>>()),(1,s::<&PV<'_,'_,'_,'_>>()),
(2,s::<&mut L<'_,u64>>()),(1,s::<&mut L<'_,u8>>()),(1,s::<usize>()),(2,s::<R<u64>>()),(4,s::<u64>()),
(2,s::<R<X<'_,V>>>()),(2,s::<X<'_,V>>()),(1,s::<R<Option<u64>>>()),(1,s::<Option<u64>>()),(1,s::<u8>()),(2,s::<R<()>>()),(1,s::<Error>())])}pub(super) const fn edge_step()->Option<u64>{sum(&[
(1,s::<&D<E>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),(1,s::<&FE<'_,'_,'_>>()),(1,s::<&PE<'_,'_,'_,'_>>()),
(2,s::<&mut L<'_,u64>>()),(1,s::<&mut L<'_,u8>>()),(6,s::<usize>()),(1,s::<&mut usize>()),(1,s::<T<'_>>()),(4,s::<bool>()),(1,s::<R<()>>()),(1,s::<R<bool>>()),(1,s::<Error>())])}
pub(super) const fn edge_emit()->Option<u64>{sum(&[
(1,s::<&D<E>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),(1,s::<&FE<'_,'_,'_>>()),(1,s::<&PE<'_,'_,'_,'_>>()),
(2,s::<&mut L<'_,u64>>()),(1,s::<&mut L<'_,u8>>()),(1,s::<usize>()),(2,s::<R<u64>>()),(4,s::<u64>()),
(2,s::<R<X<'_,E>>>()),(2,s::<X<'_,E>>()),(1,s::<R<Option<u64>>>()),(1,s::<Option<u64>>()),(1,s::<u8>()),(2,s::<R<()>>()),(1,s::<Error>())])}pub(crate) const fn query()->Option<u64>{sum(&[(2,s::<Error>()),(2,s::<R<u64>>()),(3,s::<u64>()),(1,s::<bool>()),(1,s::<Option<u64>>())])}