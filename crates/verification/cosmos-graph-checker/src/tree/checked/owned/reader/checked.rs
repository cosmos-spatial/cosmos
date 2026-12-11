use cosmos_foundation::{Error, ErrorCode, Result};
/// 已检孩子号的受检转换；不可表示为IIV。O(1)，无申请或共享写。
pub(super) fn to_node_index(value: u64) -> Result<usize> {
    let converted = cosmos_foundation::checked::checked_u64_to_usize(value);
    match converted { Some(matched) => Ok(matched), None => Err(Error::new(ErrorCode::InternalInvariantViolation)) }
}
