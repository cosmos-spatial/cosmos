//! 五个新完整父帧：参数、各分支局部、Result与传播Error保守逐槽计量。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_graph_schema::SourceTreeLayout;
use cosmos_index::U64KeySource;
use cosmos_memory::LoanBuffer;
use super::arithmetic::{size as s, sum};

pub(super) const fn build<K>() -> Option<u64> {
    sum(&[(1,s::<&U64KeySource<'_,K>>()),(1,s::<&mut LoanBuffer<'_,u64>>()),
        (1,s::<CancellationToken<'_>>()),(2,s::<Result<()>>()),(1,s::<u64>()),
        (1,s::<Result<SourceTreeLayout>>()),(1,s::<SourceTreeLayout>()),
        (3,s::<usize>()),(1,s::<bool>()),(1,s::<Error>())])
}
pub(super) const fn emit_loop() -> Option<u64> {
    sum(&[(2,s::<usize>()),(1,s::<&mut LoanBuffer<'_,u64>>()),(1,s::<CancellationToken<'_>>()),
        (1,s::<Result<bool>>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<Result<()>>())])
}
pub(super) const fn emit_step() -> Option<u64> {
    sum(&[(6,s::<usize>()),(1,s::<&mut LoanBuffer<'_,u64>>()),(1,s::<CancellationToken<'_>>()),
        (2,s::<Result<()>>()),(4,s::<bool>()),(1,s::<Result<u64>>()),(1,s::<u64>()),
        (1,s::<Error>()),(1,s::<Result<bool>>())])
}
pub(super) const fn word() -> Option<u64> {
    sum(&[(6,s::<usize>()),(3,s::<bool>()),(1,s::<Error>()),(1,s::<Result<u64>>())])
}
pub(super) const fn query() -> Option<u64> {
    sum(&[(2,s::<Result<u64>>()),(1,s::<Option<u64>>()),(4,s::<u64>()),(1,s::<bool>()),(2,s::<Error>())])
}
