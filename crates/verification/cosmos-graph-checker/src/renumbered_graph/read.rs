use cosmos_foundation::{Error,ErrorCode,Result};
use super::checked::{read64,to_usize,to_u64,add64};
/// 内部已初始化段的受检整数读取；越界IIV，无申请，O(1)。
pub(super) fn word(words:&[u64],index:u64)->Result<u64>{
    let converted=to_usize(index);let machine=converted?;let numeric=read64(words,machine);numeric
}
pub(super) fn present(words:&[u64],index:u64)->Result<bool>{
    let numeric=word(words,index);let value=numeric?;let invalid=value>1;
    if invalid{let error=Error::new(ErrorCode::InternalInvariantViolation);return Err(error);}Ok(value==1)
}
/// 私有行先受检row+1及全部边界，确保start≤end≤targets.len，内部坏界IIV。
/// O(1)精确整数，无申请/并发状态，不替代公开occurrence越界的专用错误。
pub(super) fn row_bounds(offsets:&[u64],targets:&[u64],row:u64)->Result<(u64,u64)>{
    let mut numeric=add64(row,1);let boundary=numeric?;numeric=word(offsets,row);let start=numeric?;
    numeric=word(offsets,boundary);let end=numeric?;let machine=targets.len();numeric=to_u64(machine);let length=numeric?;
    let invalid=start>end||end>length;
    if invalid{let error=Error::new(ErrorCode::InternalInvariantViolation);return Err(error);}
    let assembled=(start,end);Ok(assembled)
}
