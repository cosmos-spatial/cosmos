use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::SourceTreeCandidateView;
use cosmos_index::U64KeySource;
use cosmos_memory::LoanBuffer;
use crate::checked::observe;
use super::word::word_at;

/// 先观察取消，至多追加256字；取消保持原 len 与全部前缀。
/// 参数来自唯一布局，len<=needed且完整容量已核；O(min(剩余,256))/O(1)，
/// 精确 u64，无申请、回调、递归或并发共享写；末段直接完成。
pub(super) fn emit_step<K>(source: &U64KeySource<'_, K>, temporary: &SourceTreeCandidateView<'_, '_, '_, K>,
    tree_start: usize, needed: usize, output: &mut LoanBuffer<'_, u64>, token: CancellationToken<'_>,
) -> Result<bool> {
    let observed = observe(token);
    observed?;
    let mut at = output.len();
    let invalid = at > needed;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = needed - at;
    let long = remaining > 256;
    let chunk = if long { 256 } else { remaining };
    let end = at + chunk;
    let mut active = at < end;
    while active {
        let read = word_at(source, temporary, tree_start, at);
        let value = read?;
        let appended = output.append(value);
        appended?;
        at += 1;
        active = at < end;
    }
    let complete = at == needed;
    Ok(complete)
}
