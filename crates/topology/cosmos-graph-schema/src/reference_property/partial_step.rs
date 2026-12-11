use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::{common,property_presence::read_presence};
/// 已核两列长count，标记0不读值，1读取并核真实目标范围，其余拒绝。
/// 每项完整通过才推进；取消保持游标，错误保留合法前缀。O(256)/O(1)，
/// 精确整数，无申请/列写/共享变更；空步观察且末步无尾轮询。
pub(super) fn step(present:&[u8],values:&[u64],target_limit:u64,count:usize,next:&mut usize,cancel:CancellationToken<'_>)->Result<bool>{
    let operation=common::observe(cancel);operation?;
    let mut at=*next;let mut invalid=at>count;
    if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=count-at;let long_chunk=remaining>256;let chunk=if long_chunk{256}else{remaining};let end=at+chunk;
    let mut active=at<end;
    while active{let marked=read_presence(present,at);let marker=marked?;
        match marker{0=>{},1=>{let fetched=common::read64(values,at);let value=fetched?;invalid=value>=target_limit;if invalid{return Err(Error::new(ErrorCode::CandidateRejected));}},_=>return Err(Error::new(ErrorCode::CandidateRejected))}
        at+=1;*next=at;active=at<end;
    }
    let complete=at==count;Ok(complete)
}
