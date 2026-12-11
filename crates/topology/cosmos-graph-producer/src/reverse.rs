use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::{access::{read64,write_slot}, checked::{observe,to_usize,to_u64}};

/// 从输入末边开始，复用 offsets 的行尾原地回填；O(m)/O(1)，无动态暂存。
/// 前件为已完整前缀和、合法来源列；完成后 offsets[v+1]=P_v，尚非最终CSR。
pub(crate) fn reverse_scatter_loop(sources: &[u64], offsets: &mut [u64], out_edges: &mut [u64], token: CancellationToken<'_>) -> Result<()> {
    let mut cursor = sources.len();
    loop {
        let stepped = reverse_scatter_step(sources,offsets,out_edges,&mut cursor,token);
        let complete = stepped?;
        if complete { return Ok(()); }
    }
}

/// 先取消，再反向处理至多256边；cursor以下未处理，每行已写后缀递增。
/// 当前边仍属于剩余集合，故行尾有可减依据；不读取已改变的offsets[v]
/// 冒充固定行首。检查端点、非零行尾及两个写槽后才一并提交边号和行尾。
/// 内部失配为IIV，换算失败为容量错误；O(min(256,cursor))/O(1)。
/// 三列借用活到调用结束，无共享写入；中途状态不能作最终成功候选。
pub(crate) fn reverse_scatter_step(sources: &[u64], offsets: &mut [u64], out_edges: &mut [u64], cursor: &mut usize, token: CancellationToken<'_>) -> Result<bool> {
    let observed = observe(token); observed?;
    let count = sources.len();
    let offset_len = offsets.len();
    let mut invalid = offset_len == 0;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let vertices = offset_len-1;
    let mut at = *cursor;
    invalid = at > count;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let long_chunk = at > 256;
    let chunk = if long_chunk { 256 } else { at };
    let end = at-chunk;
    let mut active = at > end;
    while active {
        let edge = at-1;
        let mut numeric = read64(sources,edge); let source_value = numeric?;
        let mut converted = to_usize(source_value); let vertex = converted?;
        invalid = vertex >= vertices;
        if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        let boundary = vertex+1;
        numeric = read64(offsets,boundary); let row_end = numeric?;
        invalid = row_end == 0;
        if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        let next_end = row_end-1;
        converted = to_usize(next_end); let slot_index = converted?;
        numeric = to_u64(edge); let edge64 = numeric?;
        let edge_located = write_slot(out_edges,slot_index); let edge_slot = edge_located?;
        let end_located = write_slot(offsets,boundary); let end_slot = end_located?;
        *edge_slot = edge64; *end_slot = next_end;
        at = edge; *cursor = at; active = at > end;
    }
    let complete = at == 0;
    Ok(complete)
}
