use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_checker::{CheckedSourceTree, SourceTreeNodeKind};
use cosmos_index::U64KeySource;
use super::super::checked::{observe,to_u64};
use super::{Counts, readback::leaf_readback};

/// 连续扫描全部N节点，并经真实Source读取全部源叶；不假定Producer堆序。
/// 07C叶双射与本次完整扫描推出全部源出现被消费，不增加DFS或位图。
/// n为源数，O(n)时间/O(1)控制，无申请、写树、日志或共享写。
pub(super) fn scan_all<K>(checked: &CheckedSourceTree<'_,'_,'_,K>,
    source: &U64KeySource<'_,K>, keys: &[u64], token: CancellationToken<'_>) -> Result<Counts> {
    let observed = observe(token);
    observed?;
    let binding = checked.packed_for(source);
    let _packed = binding?;
    let counted = checked.node_count();
    let count = counted?;
    let n = source.len();
    let mut next = 0;
    let mut leaves = 0;
    loop {
        let next_ref = &mut next;
        let leaves_ref = &mut leaves;
        let stepped = scan_step(checked, source, keys, n, count, next_ref, leaves_ref, token);
        let complete = stepped?;
        if complete { break; }
    }
    let invalid = leaves != n;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let numeric = to_u64(next);
    let nodes = numeric?;
    let counts = (nodes, leaves);
    Ok(counts)
}

/// 同token先观察再处理最多256节点；空扫描亦观察取消。
/// 前件next由0连续推进且leaves<=n；next>count或leaves>n确定性IIV。
/// end<=count，仅成功节点更新next；取消保持已完成进度。精确整数，
/// 每步O(min(256,N-next))时间/O(1)空间，无申请、递归或共享写。
pub(super) fn scan_step<K>(checked: &CheckedSourceTree<'_,'_,'_,K>,
    source: &U64KeySource<'_,K>, keys: &[u64], n: u64, count: usize,
    next: &mut usize, leaves: &mut u64, token: CancellationToken<'_>) -> Result<bool> {
    let mut operation = observe(token);
    operation?;
    let mut at = *next;
    let mut invalid = at > count;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    invalid = *leaves > n;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = count - at;
    let long_chunk = remaining > 256;
    let chunk = if long_chunk { 256 } else { remaining };
    let end = at + chunk;
    let mut active = at < end;
    while active {
        let positioned = checked.node_position(at);
        let position = positioned?;
        let read = checked.read_node(position);
        let kind = read?;
        match kind {
            SourceTreeNodeKind::Leaf { source: source_position } => {
                operation = leaf_readback(source, keys, source_position);
                operation?;
                invalid = *leaves >= n;
                if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
                *leaves += 1;
            }
            SourceTreeNodeKind::Branch { .. } => {}
        }
        at += 1;
        *next = at;
        active = at < end;
    }
    let complete = at == count;
    Ok(complete)
}
