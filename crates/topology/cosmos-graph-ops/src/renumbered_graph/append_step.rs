use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::LoanBuffer;
use super::checked::{observe,read64,read8};
/// 每步先取消及私有游标核验，至多256字；成功append后才推进，O(256)/O(1)。
pub(super) fn copy64_step(input:&[u64],output:&mut LoanBuffer<'_,u64>,next:&mut usize,cancel:CancellationToken<'_>)->Result<bool>{
    let mut operation=observe(cancel);operation?;let length=input.len();let mut at=*next;let invalid=at>length;
    if invalid{let error=Error::new(ErrorCode::InternalInvariantViolation);return Err(error);}let remaining=length-at;let chunk=core::cmp::min(256,remaining);let end=at+chunk;
    let mut active=at<end;let mut numeric;let mut value;
    while active{numeric=read64(input,at);value=numeric?;operation=output.append(value);operation?;at+=1;*next=at;active=at<end;}
    let complete=at==length;Ok(complete)
}
/// 精确u8 0/1转u64，其他值为已成功Producer内部不变量故障；不截断或cast。
pub(super) fn copy8_step(input:&[u8],output:&mut LoanBuffer<'_,u64>,next:&mut usize,cancel:CancellationToken<'_>)->Result<bool>{
    let mut operation=observe(cancel);operation?;let length=input.len();let mut at=*next;let invalid=at>length;
    if invalid{let error=Error::new(ErrorCode::InternalInvariantViolation);return Err(error);}let remaining=length-at;let chunk=core::cmp::min(256,remaining);let end=at+chunk;
    let mut active=at<end;let mut read;let mut byte;let mut word;
    while active{read=read8(input,at);byte=read?;word=match byte{0=>0,1=>1,_=>{let error=Error::new(ErrorCode::InternalInvariantViolation);return Err(error);}};
        operation=output.append(word);operation?;at+=1;*next=at;active=at<end;}
    let complete=at==length;Ok(complete)
}
