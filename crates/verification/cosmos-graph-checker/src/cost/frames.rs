//! 每个 H 保守分别保留完整参数、局部、返回及传播 Error；不靠槽复用。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_graph_schema::{DirectedGraphSource, TopologyCsrCandidateView, VertexKind, EdgeKind};
use cosmos_index::{Domain, Position};
use cosmos_memory::{Frozen, OwnedBuffer};
use cosmos_runtime::BudgetedBuffer;
use crate::CheckedDirectedTopology;
use super::arithmetic::{size as s, sum};

type Src = DirectedGraphSource<'static>;
type View = TopologyCsrCandidateView<'static, 'static, 'static>;
type F = BudgetedBuffer<'static, u64, Frozen>;
type Ck = CheckedDirectedTopology<'static, 'static, 'static>;
type CR = core::result::Result<Ck, (Error, F)>;
type V = Domain<VertexKind>;
type E = Domain<EdgeKind>;
type EP = Position<'static, EdgeKind>;
type VP = Position<'static, VertexKind>;

pub(super) const fn check() -> Option<u64> {
    sum(&[(1,s::<&Src>()),(1,s::<F>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<&F>()),(1,s::<Result<()>>()),(2,s::<Error>()),(1,s::<(Error,F)>()),(2,s::<CR>())])
}
pub(super) const fn handoff() -> Option<u64> {
    sum(&[(1,s::<&Src>()),(1,s::<F>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<Result<()>>()),(2,s::<Error>()),(1,s::<(Error,F)>()),(1,s::<Ck>()),(1,s::<CR>())])
}
pub(super) const fn verify() -> Option<u64> {
    sum(&[(1,s::<&Src>()),(1,s::<&F>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<Result<()>>()),(1,s::<&[u64]>()),(1,s::<Result<View>>()),(1,s::<View>()),
        (1,s::<&V>()),(1,s::<&E>()),(2,s::<u64>()),(1,s::<&View>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(super) const fn offsets_loop() -> Option<u64> {
    sum(&[(1,s::<&View>()),(2,s::<u64>()),(1,s::<CancellationToken<'_>>()),
        (2,s::<u64>()),(2,s::<&mut u64>()),(1,s::<Result<bool>>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(super) const fn offsets_step() -> Option<u64> {
    sum(&[(1,s::<&View>()),(2,s::<u64>()),(2,s::<&mut u64>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<Result<()>>()),(7,s::<u64>()),(6,s::<bool>()),(1,s::<Result<u64>>()),(1,s::<Error>()),(1,s::<Result<bool>>())])
}
pub(super) const fn rows_loop() -> Option<u64> {
    sum(&[(1,s::<&Src>()),(1,s::<&View>()),(2,s::<u64>()),(1,s::<CancellationToken<'_>>()),
        (4,s::<u64>()),(2,s::<bool>()),(4,s::<&mut u64>()),(1,s::<&mut bool>()),
        (1,s::<Result<bool>>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(super) const fn rows_step() -> Option<u64> {
    sum(&[(1,s::<&Src>()),(1,s::<&View>()),(2,s::<u64>()),(4,s::<&mut u64>()),(1,s::<&mut bool>()),
        (1,s::<CancellationToken<'_>>()),(1,s::<Result<()>>()),(12,s::<u64>()),(1,s::<usize>()),
        (5,s::<bool>()),(1,s::<&E>()),(1,s::<Result<u64>>()),(1,s::<Result<EP>>()),(1,s::<EP>()),
        (1,s::<Result<VP>>()),(2,s::<VP>()),(1,s::<Error>()),(1,s::<Result<bool>>())])
}
pub(super) const fn packed_for() -> Option<u64> {
    sum(&[(1,s::<&Ck>()),(1,s::<&Src>()),(2,s::<*const Src>()),(1,s::<bool>()),
        (1,s::<&F>()),(1,s::<&[u64]>()),(1,s::<Error>()),(1,s::<Result<&[u64]>>())])
}
pub(super) const fn observe() -> Option<u64> {
    sum(&[(1,s::<CancellationToken<'_>>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(crate) const fn query() -> Option<u64> {
    sum(&[(2,s::<Error>()),(3,s::<Result<u64>>()),(5,s::<u64>()),(1,s::<Option<u64>>())])
}
pub(crate) const fn combine() -> Option<u64> {
    sum(&[(6,s::<u64>()),(2,s::<Error>()),(1,s::<bool>()),(1,s::<Option<u64>>()),(2,s::<Result<u64>>())])
}
pub(super) const fn frozen_slice() -> Option<u64> {
    sum(&[(1,s::<&F>()),(1,s::<&OwnedBuffer<u64,Frozen>>()),(2,s::<&[u64]>())])
}
pub(super) const fn drop_checked() -> Option<u64> { sum(&[(1,s::<Ck>()),(1,s::<()>())]) }
pub(super) const fn drop_frozen() -> Option<u64> { sum(&[(1,s::<F>()),(1,s::<()>())]) }
pub(super) const fn ptr_eq() -> Option<u64> { sum(&[(2,s::<*const Src>()),(1,s::<bool>())]) }

/// 各新函数无递归或重入；全部 H 之和保守支配每条新父链。
pub(super) const fn parent_terms() -> [(u64, Option<u64>); 14] {
    [(1,check()),(1,handoff()),(1,verify()),(1,offsets_loop()),(1,offsets_step()),
        (1,rows_loop()),(1,rows_step()),(1,packed_for()),(1,observe()),(1,query()),
        (1,combine()),(1,frozen_slice()),(1,drop_checked()),(1,drop_frozen())]
}
