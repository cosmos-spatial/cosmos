use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::{access::{read64,write_slot}, checked::observe};

/// 将 scatter 后行首左移并设置末m；n+1项全部恢复才成功，O(n+1)/O(1)。
/// offsets 独占非空，左移只覆盖已不再读取的低位，无动态暂存或共享写入。
pub(crate) fn restore_loop(offsets: &mut [u64], m: u64, token: CancellationToken<'_>) -> Result<()> {
    let mut cursor = 0;
    loop {
        let stepped = restore_step(offsets,m,&mut cursor,token);
        let complete = stepped?;
        if complete { return Ok(()); }
    }
}

/// 先取消，至多256个边界项；最后offset[n]=m也计一项，空图仅写唯一0。
/// cursor前为最终前缀，后部仍保存scatter结果，取消不把该混合状态当成功。
/// 读取/定位成功后才写，内部越界为IIV；O(min(256,n+1-cursor))/O(1)。
/// 无几何近似、分配、回调或共享状态，完成后不追加迟到取消。
pub(crate) fn restore_step(offsets: &mut [u64], m: u64, cursor: &mut usize, token: CancellationToken<'_>) -> Result<bool> {
    let observed = observe(token); observed?;
    let count = offsets.len();
    let mut invalid = count == 0;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let last_index = count-1;
    let mut at = *cursor;
    invalid = at > count;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = count-at;
    let long_chunk = remaining > 256;
    let chunk = if long_chunk { 256 } else { remaining };
    let end = at+chunk;
    let mut active = at < end;
    while active {
        let is_last = at == last_index;
        let mut value = m;
        if !is_last {
            let source_index = at+1;
            let numeric = read64(offsets,source_index); value = numeric?;
        }
        let located = write_slot(offsets,at); let slot = located?;
        *slot = value; at += 1; *cursor = at; active = at < end;
    }
    let complete = at == count;
    Ok(complete)
}
