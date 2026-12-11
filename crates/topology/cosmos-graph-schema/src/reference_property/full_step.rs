use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::common;
/// 调用方已核count等于完整列长；每步入口取消后最多核256引用。
/// 仅合法项推进游标；越界CandidateRejected，游标失守IIV。O(256)/O(1)，
/// 精确整数，无申请/写列/共享变更；空步观察、末步无尾轮询。
pub(super) fn step(values:&[u64],target_limit:u64,count:usize,next:&mut usize,cancel:CancellationToken<'_>)->Result<bool>{
    let operation=common::observe(cancel);operation?;
    let mut at=*next;let mut invalid=at>count;
    if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=count-at;let long_chunk=remaining>256;let chunk=if long_chunk{256}else{remaining};let end=at+chunk;
    let mut active=at<end;
    while active{let fetched=common::read64(values,at);let value=fetched?;
        invalid=value>=target_limit;if invalid{return Err(Error::new(ErrorCode::CandidateRejected));}
        at+=1;*next=at;active=at<end;
    }
    let complete=at==count;Ok(complete)
}
