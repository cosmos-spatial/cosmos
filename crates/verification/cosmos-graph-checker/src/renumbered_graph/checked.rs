//! 本组件实际使用的受检叶；完整父槽进入本组件费用，不修改旧公共能力。
use cosmos_foundation::{Error,ErrorCode,Result};
pub(super) use crate::common::observe;
/// 内部初始化片受检读取；越界IIV，O(1)，无申请/输入写入。
pub(super) fn read64(words:&[u64],index:usize)->Result<u64>{
    let found=words.get(index);match found{Some(slot)=>{let value=*slot;Ok(value)},None=>{let error=Error::new(ErrorCode::InternalInvariantViolation);Err(error)}}
}
pub(super) fn to_usize(value:u64)->Result<usize>{
    let converted=usize::try_from(value);match converted{Ok(value)=>Ok(value),Err(conversion_error)=>{let _=conversion_error;let error=Error::new(ErrorCode::RepresentationCapacityExceeded);Err(error)}}
}
pub(super) fn to_u64(value:usize)->Result<u64>{
    let converted=u64::try_from(value);match converted{Ok(value)=>Ok(value),Err(conversion_error)=>{let _=conversion_error;let error=Error::new(ErrorCode::RepresentationCapacityExceeded);Err(error)}}
}
pub(super) fn add64(left:u64,right:u64)->Result<u64>{
    let checked=left.checked_add(right);match checked{Some(value)=>Ok(value),None=>{let error=Error::new(ErrorCode::RepresentationCapacityExceeded);Err(error)}}
}
