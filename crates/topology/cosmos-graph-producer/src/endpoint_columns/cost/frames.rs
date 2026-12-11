//! 四个完整父帧；参数、具名局部、返回与传播 Error 全计，const 求值。
use cosmos_foundation::{CancellationToken as T,Error,Result as R};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E};
use cosmos_index::{Domain as D,Position as X,PermutationView as M};
use cosmos_memory::LoanBuffer as L;
use super::arithmetic::{size as s,sum};
pub(super) const fn build()->Option<u64>{sum(&[
 (1,s::<&S<'_>>()),(2,s::<&D<V>>()),(2,s::<&D<E>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),
 (2,s::<&mut L<'_,u64>>()),(1,s::<T<'_>>()),(2,s::<R<()>>()),(1,s::<u64>()),(1,s::<R<usize>>()),
 (3,s::<usize>()),(2,s::<bool>()),(1,s::<&mut usize>()),(1,s::<R<bool>>()),(1,s::<Error>())])}
pub(super) const fn step()->Option<u64>{sum(&[
 (1,s::<&S<'_>>()),(1,s::<&D<V>>()),(1,s::<&D<E>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),
 (2,s::<&mut L<'_,u64>>()),(1,s::<T<'_>>()),(6,s::<usize>()),(1,s::<&mut usize>()),(4,s::<bool>()),
 (1,s::<R<()>>()),(1,s::<R<bool>>()),(1,s::<Error>())])}
pub(super) const fn item()->Option<u64>{sum(&[
 (1,s::<&S<'_>>()),(1,s::<&D<V>>()),(1,s::<&D<E>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),
 (2,s::<&mut L<'_,u64>>()),(1,s::<usize>()),(2,s::<R<u64>>()),(3,s::<u64>()),
 (2,s::<R<X<'_,E>>>()),(2,s::<X<'_,E>>()),(4,s::<R<X<'_,V>>>()),(4,s::<X<'_,V>>()),(2,s::<R<()>>()),(1,s::<Error>())])}
pub(crate) const fn query()->Option<u64>{sum(&[(2,s::<Error>()),(2,s::<R<u64>>()),(1,s::<Option<u64>>()),(3,s::<u64>()),(1,s::<bool>())])}
