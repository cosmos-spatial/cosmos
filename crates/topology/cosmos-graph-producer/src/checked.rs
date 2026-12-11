//! Producer 自身的无分配受检标量助手，父帧另计。

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_u64_to_usize, checked_usize_to_u64};

/// 空阶段也观察取消；O(1)，无共享写入或完成资格。
pub(crate) fn observe(token: CancellationToken<'_>) -> Result<()> {
    let cancelled = token.is_cancelled();
    if cancelled { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}

/// 机器位置精确换算为逻辑编号；失败为容量错误，O(1)，无副作用。
pub(crate) fn to_u64(value: usize) -> Result<u64> {
    let converted = checked_usize_to_u64(value);
    match converted {
        Some(value) => Ok(value),
        None => Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    }
}

/// 逻辑位置精确换算为机器下标；失败为容量错误，O(1)，无副作用。
pub(crate) fn to_usize(value: u64) -> Result<usize> {
    let converted = checked_u64_to_usize(value);
    match converted {
        Some(value) => Ok(value),
        None => Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    }
}

/// 精确非负和；溢出为容量错误，O(1)，不饱和或回绕。
pub(crate) fn add64(left: u64, right: u64) -> Result<u64> {
    let sum = checked_add(left,right);
    match sum {
        Some(value) => Ok(value),
        None => Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    }
}
