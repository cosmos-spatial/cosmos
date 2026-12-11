//! 复制路径逐父完整槽；循环只持一份父，不按迭代数乘控制空间。
use cosmos_foundation::{CancellationToken as T, Error, Result as R};
use cosmos_graph_schema::{OwnedSourceTreeLayout as L, SourceTreeCandidateView as V};
use cosmos_index::{U64KeySource as Src, Position};
use cosmos_memory::LoanBuffer as Loan;
use super::arithmetic::{size as s, sum};
pub(super) const fn build<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&V<'_,'_,'_,K>>()),(1,s::<&mut Loan<'_,u64>>()),(1,s::<T<'_>>()),(2,s::<R<()>>()),(1,s::<u64>()),(1,s::<R<L>>()),(1,s::<L>()),(1,s::<&L>()),(3,s::<usize>()),(1,s::<bool>()),(2,s::<Error>())])
}
pub(super) const fn emit_loop<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&V<'_,'_,'_,K>>()),(2,s::<usize>()),(1,s::<&mut Loan<'_,u64>>()),(1,s::<T<'_>>()),(1,s::<R<bool>>()),(1,s::<bool>()),(1,s::<R<()>>()),(2,s::<Error>())])
}
pub(super) const fn emit_step<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&V<'_,'_,'_,K>>()),(6,s::<usize>()),(1,s::<&mut Loan<'_,u64>>()),(1,s::<T<'_>>()),(2,s::<R<()>>()),(4,s::<bool>()),(1,s::<R<u64>>()),(1,s::<u64>()),(1,s::<R<bool>>()),(2,s::<Error>())])
}
pub(super) const fn word<K>() -> Option<u64> {
    sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&V<'_,'_,'_,K>>()),(6,s::<usize>()),(4,s::<bool>()),(2,s::<u64>()),(2,s::<R<u64>>()),(1,s::<R<Position<'_,K>>>()),(1,s::<Position<'_,K>>()),(2,s::<Error>())])
}
