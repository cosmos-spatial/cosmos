use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::DirectedGraphSource;
use crate::{access::{read64,write_slot}, checked::{observe,to_u64,to_usize,add64}};

/// 顺序复制全部端点并计度；O(m) 时间/O(1) 控制，无分配或回调。
/// 三个独占列来自同一合法布局，开始时 offsets 清零；取消保留准确前缀。
pub(crate) fn copy_count_loop(source: &DirectedGraphSource<'_>, sources: &mut [u64], targets: &mut [u64], offsets: &mut [u64], token: CancellationToken<'_>) -> Result<()> {
    let mut cursor = 0;
    loop {
        let stepped = copy_count_step(source,sources,targets,offsets,&mut cursor,token);
        let complete = stepped?;
        if complete { return Ok(()); }
    }
}

/// 共用生产 step：先取消，再处理至多256条源边；成功返回是否全部复制。
/// 前 cursor 条两端点与来源相等，offsets[v+1] 为此前缀源为 v 的个数。
/// 单项三槽全部定位成功后才写，无中途取消；错误原样传播，内部越界为
/// IIV，数值容量失败为容量错误。O(min(256,m-cursor))，额外空间 O(1)。
/// 输入及独占列活到调用结束，无共享写入或几何近似。
pub(crate) fn copy_count_step(source: &DirectedGraphSource<'_>, sources: &mut [u64], targets: &mut [u64], offsets: &mut [u64], cursor: &mut usize, token: CancellationToken<'_>) -> Result<bool> {
    let observed = observe(token); observed?;
    let count = sources.len();
    let mut at = *cursor;
    let invalid = at > count;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = count-at;
    let long_chunk = remaining > 256;
    let chunk = if long_chunk { 256 } else { remaining };
    let end = at+chunk;
    let edges = source.edge_domain();
    let mut active = at < end;
    while active {
        let mut numeric = to_u64(at); let edge64 = numeric?;
        let edge_result = edges.position(edge64); let edge = edge_result?;
        let mut vertex_result = source.edge_source(edge); let source_position = vertex_result?;
        vertex_result = source.edge_target(edge); let target_position = vertex_result?;
        let source_value = source_position.index();
        let target_value = target_position.index();
        let converted = to_usize(source_value); let vertex = converted?;
        let boundary = vertex+1;
        numeric = read64(offsets,boundary); let old_degree = numeric?;
        numeric = add64(old_degree,1); let next_degree = numeric?;
        let source_located = write_slot(sources,at); let source_slot = source_located?;
        let target_located = write_slot(targets,at); let target_slot = target_located?;
        let degree_located = write_slot(offsets,boundary); let degree_slot = degree_located?;
        *source_slot = source_value; *target_slot = target_value; *degree_slot = next_degree;
        at += 1; *cursor = at; active = at < end;
    }
    let complete = at == count;
    Ok(complete)
}
