use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 只观察本次停止谓词；O(1)，无申请或共享写入，不覆盖已确认错误。
pub(crate) fn observe(token: CancellationToken<'_>) -> Result<()> {
    let cancelled = token.is_cancelled();
    if cancelled { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}
