//! 本组合实际使用的受检叶；只在所属新组件复用，不新增公共框架。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
pub(super) fn observe(cancel:CancellationToken<'_>)->Result<()>{let cancelled=cancel.is_cancelled();if cancelled{let error=Error::new(ErrorCode::Cancelled);Err(error)}else{Ok(())}}
pub(super) fn read64(words:&[u64],index:usize)->Result<u64>{let found=words.get(index);match found{Some(slot)=>{let value=*slot;Ok(value)},None=>{let error=Error::new(ErrorCode::InternalInvariantViolation);Err(error)}}}
pub(super) fn read8(words:&[u8],index:usize)->Result<u8>{let found=words.get(index);match found{Some(slot)=>{let value=*slot;Ok(value)},None=>{let error=Error::new(ErrorCode::InternalInvariantViolation);Err(error)}}}
pub(super) fn to_usize(value:u64)->Result<usize>{let converted=usize::try_from(value);match converted{Ok(value)=>Ok(value),Err(conversion_error)=>{let _=conversion_error;let error=Error::new(ErrorCode::RepresentationCapacityExceeded);Err(error)}}}
pub(super) fn to_u64(value:usize)->Result<u64>{let converted=u64::try_from(value);match converted{Ok(value)=>Ok(value),Err(conversion_error)=>{let _=conversion_error;let error=Error::new(ErrorCode::RepresentationCapacityExceeded);Err(error)}}}
pub(super) fn add64(left:u64,right:u64)->Result<u64>{let checked=left.checked_add(right);match checked{Some(value)=>Ok(value),None=>{let error=Error::new(ErrorCode::RepresentationCapacityExceeded);Err(error)}}}
