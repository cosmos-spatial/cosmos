use cosmos_foundation::{Error, ErrorCode, Result};

/// 只读全初始化切片；内部越界为 IIV，O(1)，无分配或几何精度运算。
pub(crate) fn read64(slice: &[u64], index: usize) -> Result<u64> {
    let found = slice.get(index);
    match found {
        Some(&value) => Ok(value),
        None => Err(Error::new(ErrorCode::InternalInvariantViolation)),
    }
}

/// 定位独占初始化槽，成功寿命只绑定 slice；内部越界为 IIV。
/// O(1)，无分配或写入；调用者先取得单项全部必要槽，才提交该项写入。
pub(crate) fn write_slot(slice: &mut [u64], index: usize) -> Result<&mut u64> {
    let found = slice.get_mut(index);
    match found {
        Some(slot) => Ok(slot),
        None => Err(Error::new(ErrorCode::InternalInvariantViolation)),
    }
}

/// 单值定位成功后写入；内部越界为 IIV 且不写，O(1)，无共享状态。
pub(crate) fn write64(slice: &mut [u64], index: usize, value: u64) -> Result<()> {
    let located = write_slot(slice,index);
    let slot = located?;
    *slot = value;
    Ok(())
}
