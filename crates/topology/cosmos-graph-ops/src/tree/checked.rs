use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 仅观察传入同一取消状态，不重置、不注册回调；O(1)，无申请或共享写。
pub(super) fn observe(token: CancellationToken<'_>) -> Result<()> {
    let cancelled = token.is_cancelled();
    if cancelled { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}

/// 精确尺寸转换；不可表示为容量错误，O(1)，无截断、申请或共享写。
pub(super) fn to_u64(value: usize) -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let checked = cosmos_foundation::checked::checked_usize_to_u64(value);
    let numeric = checked.ok_or(size_error);
    numeric
}

/// 精确容量相加；不可表示为容量错误，O(1)，无饱和、申请或共享写。
pub(super) fn add64(left: u64, right: u64) -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let checked = cosmos_foundation::checked::checked_add(left, right);
    let numeric = checked.ok_or(size_error);
    numeric
}
