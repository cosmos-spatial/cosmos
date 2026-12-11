use cosmos_foundation::{Error,ErrorCode,Result};
/// 宿主精确相加；O(1)，无申请/共享状态，失败不截断。
pub(super) fn add(left:u64,right:u64)->Result<u64>{let checked=left.checked_add(right);match checked{Some(value)=>Ok(value),None=>{let code=ErrorCode::RepresentationCapacityExceeded;let error=Error::new(code);Err(error)}}}
/// 宿主精确相减；O(1)，无申请/共享状态，负值失败。
pub(super) fn sub(left:u64,right:u64)->Result<u64>{let checked=left.checked_sub(right);match checked{Some(value)=>Ok(value),None=>{let code=ErrorCode::RepresentationCapacityExceeded;let error=Error::new(code);Err(error)}}}
