use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 宿主入口先受理取消；O(1)，无申请，不覆盖已确认错误。
pub(super) fn observe(token: CancellationToken<'_>) -> Result<()> {
    let cancelled = token.is_cancelled();
    if cancelled { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}
