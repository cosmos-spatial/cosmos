use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::{access::{read64,write_slot}, checked::{observe,add64}};

/// 将每顶点 degree 原地变为完整前缀，末项必须等于 m。
/// 前件 offsets 非空、首0且 degree 总和为m；O(n)/O(1)，无分配或共享写入。
pub(crate) fn prefix_loop(offsets: &mut [u64], m: u64, token: CancellationToken<'_>) -> Result<()> {
    let mut cursor = 0;
    let mut sum = 0;
    loop {
        let stepped = prefix_step(offsets,m,&mut cursor,&mut sum,token);
        let complete = stepped?;
        if complete { return Ok(()); }
    }
}

/// 先取消，至多256个顶点前缀；cursor/sum 保存精确完成边界与非负和。
/// 每项先受检加法、m上界和定位，再写；末和不等m为IIV，溢出为容量错误。
/// 空顶点也观察取消。O(min(256,n-cursor)) 时间/O(1) 控制，精确整数；
/// 独占 offsets，失败只保留已完成前缀，不授予 CSR 成功资格。
pub(crate) fn prefix_step(offsets: &mut [u64], m: u64, cursor: &mut usize, sum: &mut u64, token: CancellationToken<'_>) -> Result<bool> {
    let observed = observe(token); observed?;
    let offset_len = offsets.len();
    let mut invalid = offset_len == 0;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let count = offset_len-1;
    let mut at = *cursor;
    invalid = at > count;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = count-at;
    let long_chunk = remaining > 256;
    let chunk = if long_chunk { 256 } else { remaining };
    let end = at+chunk;
    let mut running = *sum;
    let mut active = at < end;
    while active {
        let boundary = at+1;
        let mut numeric = read64(offsets,boundary); let degree = numeric?;
        numeric = add64(running,degree); let next_sum = numeric?;
        invalid = next_sum > m;
        if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        let located = write_slot(offsets,boundary); let slot = located?;
        *slot = next_sum; running = next_sum; at += 1;
        *cursor = at; *sum = running; active = at < end;
    }
    let complete = at == count;
    if complete {
        invalid = running != m;
        if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    }
    Ok(complete)
}
