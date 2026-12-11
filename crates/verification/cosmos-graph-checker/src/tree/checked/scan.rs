use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::SourceTreeCandidateView;
use cosmos_memory::{Bitmap, Ready};
use crate::common::observe;
use super::{arithmetic::to_u64, branch::check_branch, leaf::check_leaf};

/// 私有零 cursor 连续扫描完整 N 节点，完成只取实际 cursor==N。
/// 输入固定只读且 marks 已完整 reset；O(N) 时间/O(1) 控制空间，无申请或
/// 递归。不以位图覆盖代替输入扫描，空扫描仍进入一步观察取消。
pub(super) fn scan_loop<K>(view: &SourceTreeCandidateView<'_, '_, '_, K>, n: u64,
    nodes: u64, parents: u64, marks: &mut Bitmap<'_, Ready>, token: CancellationToken<'_>,
) -> Result<()> {
    let mut next = 0;
    loop {
        let next_ref = &mut next;
        let marks_ref = &mut *marks;
        let stepped = scan_step(view, n, nodes, parents, marks_ref, next_ref, token);
        let complete = stepped?;
        if complete { return Ok(()); }
    }
}

/// 先观察同一调用取消，每步最多256节点，成功检查后才推进 cursor。
///
/// n/N/P 来自同一 View/Source 的受检布局；next 仅由私有 loop 从0推进。
/// 取消保持已完成 cursor/位，旧调用应终止，不能换 token 续扫。孩子编号
/// 严格后于父，源号精确限定 [0,n)，两个位域可共用同一字节。
/// 时间 O(min(剩余,256))、控制 O(1)，无申请、回调或并发共享写。
pub(super) fn scan_step<K>(view: &SourceTreeCandidateView<'_, '_, '_, K>, n: u64,
    nodes: u64, parents: u64, marks: &mut Bitmap<'_, Ready>, next: &mut usize,
    token: CancellationToken<'_>,
) -> Result<bool> {
    let mut operation = observe(token);
    operation?;
    let count = view.node_count();
    let mut at = *next;
    let invalid = at > count;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = count - at;
    let long_chunk = remaining > 256;
    let chunk = if long_chunk { 256 } else { remaining };
    let end = at + chunk;
    let mut active = at < end;
    while active {
        let mut numeric = view.right_value(at);
        let right = numeric?;
        numeric = view.left_or_source_value(at);
        let left = numeric?;
        let is_leaf = right == 0;
        if is_leaf {
            operation = check_leaf(left, n, parents, marks);
        } else {
            numeric = to_u64(at);
            let node = numeric?;
            operation = check_branch(node, left, right, nodes, marks);
        }
        operation?;
        at += 1;
        *next = at;
        active = at < end;
    }
    let complete = at == count;
    Ok(complete)
}
