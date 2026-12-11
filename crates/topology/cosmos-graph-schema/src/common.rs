//! schema 自身的受检叶操作；调用父帧在本 crate 的费用中另计。

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_u64_to_usize, checked_usize_to_u64};

/// 观察入口取消，空工作也执行；O(1)，无分配、回调或共享写入。
pub(crate) fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    let cancelled = cancel.is_cancelled();
    if cancelled { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}

/// 只读实际初始化切片；内部越界返回 IIV，O(1)，无分配或 panic。
pub(crate) fn read64(slice: &[u64], index: usize) -> Result<u64> {
    let found = slice.get(index);
    match found {
        Some(&value) => Ok(value),
        None => Err(Error::new(ErrorCode::InternalInvariantViolation)),
    }
}

/// 精确换算实际机器长度；不可表示返回容量错误，O(1)，无副作用。
pub(crate) fn to_u64(value: usize) -> Result<u64> {
    let converted = checked_usize_to_u64(value);
    match converted {
        Some(value) => Ok(value),
        None => Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    }
}

/// 精确换算已检逻辑下标；不可表示返回容量错误，O(1)，无副作用。
pub(crate) fn to_usize(value: u64) -> Result<usize> {
    let converted = checked_u64_to_usize(value);
    match converted {
        Some(value) => Ok(value),
        None => Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    }
}

/// 精确非负加法；溢出返回容量错误，O(1)，不采用饱和或机器回绕。
pub(crate) fn add64(left: u64, right: u64) -> Result<u64> {
    let sum = checked_add(left, right);
    match sum {
        Some(value) => Ok(value),
        None => Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    }
}
