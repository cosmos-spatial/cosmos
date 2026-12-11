use cosmos_foundation::{Error, ErrorCode, Result};

/// 从实际初始化标记列受检读取；内部越界为IIV，O(1)，无申请或输入修改。
pub(crate) fn read_presence(present: &[u8], at: usize) -> Result<u8> {
    let found = present.get(at);
    match found {
        Some(value_ref) => {
            let value = *value_ref;
            Ok(value)
        }
        None => Err(Error::new(ErrorCode::InternalInvariantViolation)),
    }
}
