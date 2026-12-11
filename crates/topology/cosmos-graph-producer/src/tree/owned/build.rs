use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::{OwnedSourceTreeLayout, SourceTreeCandidateView};
use cosmos_index::U64KeySource;
use cosmos_memory::LoanBuffer;
use crate::checked;
use super::emit_loop::emit_loop;

/// 逐出现复制真实原键及临时两树列到同一完整前缀，不复制已检结论。
/// 入口先取消、核真实 Source 绑定、完整布局及容量，然后才 truncate。
/// 失败保留已完成前缀；空源写头0。每步至多256字，最后一步不迟轮询。
/// n为源数，O(n)时间/O(1)控制，无新申请、递归、unsafe或共享可写状态；
/// 输入和临时 View 保持只读，output 独占，不封存、不认证或发布。
pub fn build_owned_source_tree<K>(source: &U64KeySource<'_, K>,
    temporary: &SourceTreeCandidateView<'_, '_, '_, K>, output: &mut LoanBuffer<'_, u64>,
    token: CancellationToken<'_>,
) -> Result<()> {
    let mut operation = checked::observe(token);
    operation?;
    operation = temporary.check_source(source);
    operation?;
    let n = source.len();
    let requested = OwnedSourceTreeLayout::new(n);
    let layout = requested?;
    let layout_ref = &layout;
    let start = layout_ref.tree_start();
    let needed = layout_ref.element_count();
    let capacity = output.capacity();
    let invalid = capacity < needed;
    if invalid { return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)); }
    operation = output.truncate(0);
    operation?;
    operation = emit_loop(source, temporary, start, needed, output, token);
    operation?;
    Ok(())
}
