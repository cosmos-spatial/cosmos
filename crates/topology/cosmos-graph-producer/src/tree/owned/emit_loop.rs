use cosmos_foundation::{CancellationToken, Result};
use cosmos_graph_schema::SourceTreeCandidateView;
use cosmos_index::U64KeySource;
use cosmos_memory::LoanBuffer;
use super::emit_step::emit_step;

/// 输出 len 是唯一进度；每段返回前都已 append 真实初始化字。
/// 前件为同源 View 与完整容量已核；O(n)时间/O(1)控制，不申请/递归/共享写。
pub(super) fn emit_loop<K>(source: &U64KeySource<'_, K>, temporary: &SourceTreeCandidateView<'_, '_, '_, K>,
    tree_start: usize, needed: usize, output: &mut LoanBuffer<'_, u64>, token: CancellationToken<'_>,
) -> Result<()> {
    loop {
        let stepped = emit_step(source, temporary, tree_start, needed, output, token);
        let complete = stepped?;
        if complete { return Ok(()); }
    }
}
