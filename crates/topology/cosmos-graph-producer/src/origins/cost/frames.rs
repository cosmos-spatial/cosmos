//! 入口、V/E各step/head/emit及查询八父，完整Result/返回和传播错误均计。
use cosmos_foundation::{CancellationToken as T,Error,Result as R};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,OriginalSourceKind as O,VertexOriginsView as OV,EdgeOriginsView as OE};
use cosmos_index::{Domain as D,Position as X,PermutationView as M};
use cosmos_memory::LoanBuffer as L;
use super::arithmetic::{size as s,sum};
pub(super) const fn frames()->[Option<u64>;8]{[
sum(&[(2,s::<&S<'_>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),(1,s::<&OV<'_,'_,'_,'_>>()),(1,s::<&OE<'_,'_,'_,'_>>()),(1,s::<&D<O>>()),(4,s::<&mut L<'_,u64>>()),(1,s::<T<'_>>()),(2,s::<&D<V>>()),(2,s::<&D<E>>()),(10,s::<u64>()),(1,s::<R<u64>>()),(1,s::<R<usize>>()),(5,s::<usize>()),(4,s::<&mut u64>()),(1,s::<&mut bool>()),(3,s::<bool>()),(1,s::<R<bool>>()),(2,s::<R<()>>()),(1,s::<Error>())]),
sum(&[(1,s::<&D<V>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&OV<'_,'_,'_,'_>>()),(1,s::<&D<O>>()),(2,s::<&mut L<'_,u64>>()),(4,s::<&mut u64>()),(1,s::<&mut bool>()),(1,s::<T<'_>>()),(7,s::<u64>()),(4,s::<usize>()),(4,s::<bool>()),(1,s::<R<u64>>()),(1,s::<R<usize>>()),(1,s::<R<()>>()),(1,s::<R<bool>>()),(1,s::<Error>())]),
sum(&[(1,s::<&D<V>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&OV<'_,'_,'_,'_>>()),(1,s::<&mut L<'_,u64>>()),(2,s::<&mut u64>()),(1,s::<&mut bool>()),(3,s::<u64>()),(2,s::<R<X<'_,V>>>()),(2,s::<X<'_,V>>()),(1,s::<R<u64>>()),(1,s::<bool>()),(2,s::<R<()>>()),(1,s::<Error>())]),
sum(&[(1,s::<&D<V>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&OV<'_,'_,'_,'_>>()),(1,s::<&D<O>>()),(2,s::<&mut L<'_,u64>>()),(4,s::<&mut u64>()),(1,s::<&mut bool>()),(7,s::<u64>()),(2,s::<R<X<'_,V>>>()),(2,s::<X<'_,V>>()),(1,s::<R<X<'_,O>>>()),(1,s::<X<'_,O>>()),(1,s::<R<u64>>()),(1,s::<bool>()),(2,s::<R<()>>()),(1,s::<Error>())]),
sum(&[(1,s::<&D<E>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),(1,s::<&OE<'_,'_,'_,'_>>()),(1,s::<&D<O>>()),(2,s::<&mut L<'_,u64>>()),(4,s::<&mut u64>()),(1,s::<&mut bool>()),(1,s::<T<'_>>()),(7,s::<u64>()),(4,s::<usize>()),(4,s::<bool>()),(1,s::<R<u64>>()),(1,s::<R<usize>>()),(1,s::<R<()>>()),(1,s::<R<bool>>()),(1,s::<Error>())]),
sum(&[(1,s::<&D<E>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),(1,s::<&OE<'_,'_,'_,'_>>()),(1,s::<&mut L<'_,u64>>()),(2,s::<&mut u64>()),(1,s::<&mut bool>()),(3,s::<u64>()),(2,s::<R<X<'_,E>>>()),(2,s::<X<'_,E>>()),(1,s::<R<u64>>()),(1,s::<bool>()),(2,s::<R<()>>()),(1,s::<Error>())]),
sum(&[(1,s::<&D<E>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),(1,s::<&OE<'_,'_,'_,'_>>()),(1,s::<&D<O>>()),(2,s::<&mut L<'_,u64>>()),(4,s::<&mut u64>()),(1,s::<&mut bool>()),(7,s::<u64>()),(2,s::<R<X<'_,E>>>()),(2,s::<X<'_,E>>()),(1,s::<R<X<'_,O>>>()),(1,s::<X<'_,O>>()),(1,s::<R<u64>>()),(1,s::<bool>()),(2,s::<R<()>>()),(1,s::<Error>())]),
query()
]}

/// 原完整父数组末项的查询 H；供本图静态投影按数值复用，公式保持单源。
pub(crate) const fn query()->Option<u64>{sum(&[(2,s::<Error>()),(2,s::<R<u64>>()),(3,s::<u64>()),(1,s::<bool>()),(1,s::<Option<u64>>())])}
