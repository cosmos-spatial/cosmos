//! 完整父帧按参数、具名局部、完整聚合、返回及传播错误计量；仅const求值。
use cosmos_foundation::{CancellationToken as T,Error,Result as R};
use crate::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,EdgeVertexReferenceView as F,PartialVertexEdgeReferenceView as P};
use cosmos_index::{Domain as D,Position as X};
use crate::cost::arithmetic::{size as s,sum};
pub(super) const fn full_construct()->Option<u64>{sum(&[(1,s::<&S<'_>>()),(1,s::<&[u64]>()),(1,s::<T<'_>>()),(1,s::<R<()>>()),(1,s::<&D<E>>()),(1,s::<&D<V>>()),(2,s::<u64>()),(1,s::<R<usize>>()),(3,s::<usize>()),(1,s::<&mut usize>()),(2,s::<bool>()),(1,s::<R<bool>>()),(1,s::<F<'_,'_,'_>>()),(1,s::<Error>()),(1,s::<R<F<'_,'_,'_>>>())])}
pub(super) const fn partial_construct()->Option<u64>{sum(&[(1,s::<&S<'_>>()),(1,s::<&[u8]>()),(1,s::<&[u64]>()),(1,s::<T<'_>>()),(1,s::<R<()>>()),(1,s::<&D<V>>()),(1,s::<&D<E>>()),(2,s::<u64>()),(1,s::<R<usize>>()),(4,s::<usize>()),(1,s::<&mut usize>()),(2,s::<bool>()),(1,s::<R<bool>>()),(1,s::<P<'_,'_,'_,'_>>()),(1,s::<Error>()),(1,s::<R<P<'_,'_,'_,'_>>>())])}
pub(super) const fn full_scan()->Option<u64>{sum(&[(1,s::<&[u64]>()),(2,s::<u64>()),(5,s::<usize>()),(1,s::<&mut usize>()),(1,s::<T<'_>>()),(1,s::<R<()>>()),(4,s::<bool>()),(1,s::<R<u64>>()),(1,s::<Error>()),(1,s::<R<bool>>())])}
pub(super) const fn partial_scan()->Option<u64>{sum(&[(1,s::<&[u8]>()),(1,s::<&[u64]>()),(2,s::<u64>()),(5,s::<usize>()),(1,s::<&mut usize>()),(1,s::<T<'_>>()),(1,s::<R<()>>()),(4,s::<bool>()),(1,s::<R<u8>>()),(1,s::<u8>()),(1,s::<R<u64>>()),(1,s::<Error>()),(1,s::<R<bool>>())])}
pub(super) const fn source_pair()->Option<u64>{sum(&[(2,s::<&S<'_>>()),(2,s::<&D<V>>()),(2,s::<&D<E>>()),(2,s::<*const D<V>>()),(2,s::<*const D<E>>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<R<()>>())])}
pub(super) const fn full_check_source()->Option<u64>{sum(&[(1,s::<&F<'_,'_,'_>>()),(2,s::<&S<'_>>()),(1,s::<R<()>>())])}
pub(super) const fn partial_check_source()->Option<u64>{sum(&[(1,s::<&P<'_,'_,'_,'_>>()),(2,s::<&S<'_>>()),(1,s::<R<()>>())])}
pub(super) const fn full_len()->Option<u64>{sum(&[(1,s::<&F<'_,'_,'_>>()),(1,s::<&S<'_>>()),(1,s::<&D<E>>()),(1,s::<u64>())])}
pub(super) const fn partial_len()->Option<u64>{sum(&[(1,s::<&P<'_,'_,'_,'_>>()),(1,s::<&S<'_>>()),(1,s::<&D<V>>()),(1,s::<u64>())])}
pub(super) const fn full_read()->Option<u64>{sum(&[(1,s::<&F<'_,'_,'_>>()),(1,s::<X<'_,E>>()),(1,s::<&S<'_>>()),(1,s::<&D<E>>()),(1,s::<&D<V>>()),(2,s::<R<u64>>()),(2,s::<u64>()),(1,s::<R<usize>>()),(1,s::<usize>()),(1,s::<Error>()),(1,s::<R<X<'_,V>>>())])}
pub(super) const fn partial_read()->Option<u64>{sum(&[(1,s::<&P<'_,'_,'_,'_>>()),(1,s::<X<'_,V>>()),(1,s::<&S<'_>>()),(1,s::<&D<V>>()),(1,s::<&D<E>>()),(2,s::<R<u64>>()),(2,s::<u64>()),(1,s::<R<usize>>()),(1,s::<usize>()),(1,s::<R<u8>>()),(1,s::<u8>()),(1,s::<R<X<'_,E>>>()),(1,s::<X<'_,E>>()),(1,s::<Option<X<'_,E>>>()),(1,s::<Error>()),(1,s::<R<Option<X<'_,E>>>>())])}
pub(crate) const fn query()->Option<u64>{sum(&[(2,s::<R<u64>>()),(1,s::<Option<u64>>()),(2,s::<u64>()),(2,s::<Error>())])}

pub(super) use crate::property_presence::cost::{presence_read,u8_len,u8_get};
