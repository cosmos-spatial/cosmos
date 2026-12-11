use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::{DirectedGraphSource, VertexKind, EdgeKind};
use cosmos_index::PermutationView;
use crate::common::observe;

/// 生产共用步进；前件是四域已绑定且count为旧E长，next为已通过边数。
/// 先取消再核next<=count，至多256边；两端均通过才推进，错误不跳过当前
/// 边。0<=at<=end<=count使差/和/增量不回绕。空步仍观察，末步直接完成。
/// 时间O(min(256,count-next))，控制O(1)，无申请、单边中轮询或共享写。
pub(super) fn step(old: &DirectedGraphSource<'_>, new: &DirectedGraphSource<'_>,
    vertices: &PermutationView<'_, '_, '_, '_, VertexKind>,
    edges: &PermutationView<'_, '_, '_, '_, EdgeKind>, count: u64, next: &mut u64,
    cancel: CancellationToken<'_>) -> Result<bool> {
    let mut operation = observe(cancel);
    operation?;
    let mut at = *next;
    let invalid = at > count;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = count-at;
    let long_chunk = remaining > 256;
    let chunk = if long_chunk { 256 } else { remaining };
    let end = at+chunk;
    let mut active = at < end;
    while active {
        operation = super::edge::check_edge(old,new,vertices,edges,at);
        operation?;
        at += 1;
        *next = at;
        active = at < end;
    }
    let complete = at == count;
    Ok(complete)
}
