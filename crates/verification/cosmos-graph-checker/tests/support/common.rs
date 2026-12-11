use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 安全读取手列 fixture 的一个元素；O(1)，无申请或共享写入，越界 IIV。
pub(super) fn read64(slice: &[u64], index: usize) -> Result<u64> {
    let found = slice.get(index);
    match found {
        Some(&value) => Ok(value),
        None => Err(Error::new(ErrorCode::InternalInvariantViolation)),
    }
}

/// 有界宿主入口/步骤只观察取消；O(1)，无申请，不覆盖已确认错误。
pub(super) fn observe(token: CancellationToken<'_>) -> Result<()> {
    let cancelled = token.is_cancelled();
    if cancelled { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}
