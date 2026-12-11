use cosmos_foundation::{Error, ErrorCode, Result};

/// 精确转换本树孩子号；不可表示说明已检内部不变量失效，而非新请求超限。
/// O(1) 时间/空间，无截断、申请或共享写；不调用 Producer 助手。
pub(super) fn to_node_index(value: u64) -> Result<usize> {
    let checked = cosmos_foundation::checked::checked_u64_to_usize(value);
    match checked {
        Some(index) => Ok(index),
        None => Err(Error::new(ErrorCode::InternalInvariantViolation)),
    }
}
