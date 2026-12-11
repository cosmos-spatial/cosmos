use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_usize_to_u64};

/// 精确尺寸转换；不可表示返回容量错误，O(1)，无申请或共享状态。
pub(super) fn to_u64(value: usize) -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let checked = checked_usize_to_u64(value);
    let numeric = checked.ok_or(size_error);
    numeric
}
/// 精确受检加法；不截断/饱和，O(1)，无申请或共享状态。
pub(super) fn add64(left: u64, right: u64) -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let checked = checked_add(left, right);
    let numeric = checked.ok_or(size_error);
    numeric
}
