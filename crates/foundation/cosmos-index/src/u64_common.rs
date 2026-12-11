//! 整数索引的受检叶操作；错误不携带伪造阶段或原输入位置。

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_u64_to_usize, checked_usize_to_u64};

/// 每个有界步骤入口观察取消，O(1)，无申请或回调。
pub(crate) fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    let cancelled = cancel.is_cancelled();
    if cancelled { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}

/// 仅从实际切片范围读取；越界为IIV，O(1)，不读未初始化存储。
pub(crate) fn read_u64(slice: &[u64], index: usize) -> Result<u64> {
    let found = slice.get(index);
    match found {
        Some(&value) => Ok(value),
        None => Err(Error::new(ErrorCode::InternalInvariantViolation)),
    }
}

/// 精确转换索引，失败为表示容量错误，O(1)。
pub(crate) fn to_usize(value: u64) -> Result<usize> {
    let converted = checked_u64_to_usize(value);
    match converted {
        Some(value) => Ok(value),
        None => Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    }
}

/// 精确转换真实切片长度或秩，失败为表示容量错误，O(1)。
pub(crate) fn to_u64(value: usize) -> Result<u64> {
    let converted = checked_usize_to_u64(value);
    match converted {
        Some(value) => Ok(value),
        None => Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    }
}

/// 扫描输出所需n+1受检计算，拒绝溢出，O(1)，无副作用。
pub(crate) fn checked_count_plus_one(value: u64) -> Result<u64> {
    let sum = checked_add(value, 1);
    match sum {
        Some(value) => Ok(value),
        None => Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    }
}
