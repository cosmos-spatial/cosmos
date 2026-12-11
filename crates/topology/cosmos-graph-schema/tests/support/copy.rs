use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::LoanBuffer;

/// 手列候选进入真实 owner 的有界复制；不是图 Producer。保持精确初始化
/// 前缀，取消/失败不交付完整候选；O(N) 时间/O(1) 额外控制空间，无申请。
pub fn copy_fixture(words: &[u64], output: &mut LoanBuffer<'_,u64>, cancel: CancellationToken<'_>) -> Result<()> {
    loop {
        let stepped = copy_fixture_step(words,output,cancel);
        let complete = stepped?;
        if complete { return Ok(()); }
    }
}

/// 每步至多 256 次 append；唯一进度来自 loan.len，不另存平行游标。
/// 先取消再检查 at<=count，成功写入后才增加 at；O(1) 工作/控制空间，
/// 失败保持实际已初始化前缀，无分配、回调或共享写入。
pub fn copy_fixture_step(words: &[u64], output: &mut LoanBuffer<'_,u64>, cancel: CancellationToken<'_>) -> Result<bool> {
    let cancelled = cancel.is_cancelled();
    if cancelled { return Err(Error::new(ErrorCode::Cancelled)); }
    let count = words.len();
    let mut at = output.len();
    let invalid = at > count;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = count-at;
    let long_chunk = remaining > 256;
    let chunk = if long_chunk { 256 } else { remaining };
    let end = at+chunk;
    let mut active = at < end;
    while active {
        let found = words.get(at);
        match found {
            Some(&value) => { let appended = output.append(value); appended?; }
            None => return Err(Error::new(ErrorCode::InternalInvariantViolation)),
        }
        at += 1;
        active = at < end;
    }
    let complete = at == count;
    Ok(complete)
}
