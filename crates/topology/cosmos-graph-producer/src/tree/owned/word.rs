use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_graph_schema::SourceTreeCandidateView;
use cosmos_index::U64KeySource;
use crate::checked::to_u64;

/// 按唯一完整槽位选择头、原出现键或旧树左右列。
/// slot<完整字数且tree_start来自同一Source布局；键经真实position/read，
/// 树经View受检读取。不排序、不去重、不缓存；O(1)，无申请或共享写。
pub(super) fn word_at<K>(source: &U64KeySource<'_, K>, temporary: &SourceTreeCandidateView<'_, '_, '_, K>,
    tree_start: usize, slot: usize,
) -> Result<u64> {
    let header = slot == 0;
    if header {
        let header_n = source.len();
        return Ok(header_n);
    }
    let key = slot < tree_start;
    if key {
        let source_index = slot - 1;
        let converted = to_u64(source_index);
        let index64 = converted?;
        let located = source.position(index64);
        let position = located?;
        return source.read(position);
    }
    let tree_slot = slot - tree_start;
    let nodes = temporary.node_count();
    let right = tree_slot >= nodes;
    let node = if right { tree_slot - nodes } else { tree_slot };
    let invalid = node >= nodes;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    if right { temporary.right_value(node) } else { temporary.left_or_source_value(node) }
}
