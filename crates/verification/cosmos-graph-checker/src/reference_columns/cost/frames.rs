//! 完整父帧按参数、具名局部、完整聚合、返回及传播错误计量；仅const求值。
use cosmos_foundation::{CancellationToken as T,Error,Result as R};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,EdgeVertexReferenceView as F,PartialVertexEdgeReferenceView as P};
use cosmos_index::{Domain as D,Position as X,PermutationView as M};

use super::arithmetic::{size as s,sum};
pub(super) const fn entry()->Option<u64>{sum(&[(2,s::<&S<'_>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),(2,s::<&F<'_,'_,'_>>()),(2,s::<&P<'_,'_,'_,'_>>()),(1,s::<T<'_>>()),(2,s::<&D<V>>()),(2,s::<&D<E>>()),(3,s::<u64>()),(1,s::<&mut u64>()),(1,s::<R<bool>>()),(1,s::<bool>()),(2,s::<R<()>>()),(1,s::<Error>())])}
pub(super) const fn vertex_step()->Option<u64>{sum(&[(1,s::<&D<V>>()),(1,s::<&D<E>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),(2,s::<&P<'_,'_,'_,'_>>()),(1,s::<T<'_>>()),(5,s::<u64>()),(1,s::<&mut u64>()),(4,s::<bool>()),(1,s::<R<()>>()),(1,s::<R<bool>>()),(1,s::<Error>())])}
pub(super) const fn edge_step()->Option<u64>{sum(&[(1,s::<&D<E>>()),(1,s::<&D<V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(2,s::<&F<'_,'_,'_>>()),(1,s::<T<'_>>()),(5,s::<u64>()),(1,s::<&mut u64>()),(4,s::<bool>()),(1,s::<R<()>>()),(1,s::<R<bool>>()),(1,s::<Error>())])}
pub(super) const fn vertex_item()->Option<u64>{sum(&[(1,s::<&D<V>>()),(1,s::<&D<E>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),(2,s::<&P<'_,'_,'_,'_>>()),(3,s::<u64>()),(2,s::<R<X<'_,V>>>()),(2,s::<X<'_,V>>()),(2,s::<R<Option<X<'_,E>>>>()),(2,s::<Option<X<'_,E>>>()),(1,s::<R<X<'_,E>>>()),(3,s::<X<'_,E>>()),(1,s::<R<u64>>()),(1,s::<bool>()),(1,s::<R<()>>()),(1,s::<Error>())])}
pub(super) const fn edge_item()->Option<u64>{sum(&[(1,s::<&D<E>>()),(1,s::<&D<V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(2,s::<&F<'_,'_,'_>>()),(3,s::<u64>()),(2,s::<R<X<'_,E>>>()),(2,s::<X<'_,E>>()),(3,s::<R<X<'_,V>>>()),(3,s::<X<'_,V>>()),(1,s::<R<u64>>()),(1,s::<bool>()),(1,s::<R<()>>()),(1,s::<Error>())])}
pub(crate) const fn query()->Option<u64>{sum(&[(2,s::<Error>()),(2,s::<R<u64>>()),(3,s::<u64>()),(1,s::<bool>()),(1,s::<Option<u64>>())])}
