use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::LoanBuffer;
use super::checked::{observe,read64};
/// 精确0/1表示桥：全容量预检后重新截短，从头解码。坏字CandidateRejected，
/// 错误只保留真实成功前缀，禁止沿Err游标续跑。O(n)/O(1)，无申请或别名写。
pub(super) fn decode_presence(words:&[u64],lane:&mut LoanBuffer<'_,u8>,cancel:CancellationToken<'_>)->Result<()>{
    let mut operation=observe(cancel);operation?;let length=words.len();let capacity=lane.capacity();let invalid=capacity<length;
    if invalid{let error=Error::new(ErrorCode::RepresentationCapacityExceeded);return Err(error);}
    operation=observe(cancel);operation?;operation=lane.truncate(0);operation?;
    let mut next=0;let next_ref=&mut next;let mut stepped;let mut complete;
    loop{stepped=decode_step(words,lane,next_ref,cancel);complete=stepped?;if complete{break;}}Ok(())
}
/// 每步先取消再核真实lane.len()==next，最多256字；空步同样观察，末步无尾观察。
pub(super) fn decode_step(words:&[u64],lane:&mut LoanBuffer<'_,u8>,next:&mut usize,cancel:CancellationToken<'_>)->Result<bool>{
    let mut operation=observe(cancel);operation?;let length=words.len();let mut at=*next;
    let lane_ref:&LoanBuffer<'_,u8>=lane;let actual=lane_ref.len();let invalid=at>length||actual!=at;
    if invalid{let error=Error::new(ErrorCode::InternalInvariantViolation);return Err(error);}
    let remaining=length-at;let chunk=core::cmp::min(256,remaining);let end=at+chunk;
    let mut active=at<end;let mut numeric;let mut word;let mut byte;
    while active{numeric=read64(words,at);word=numeric?;
        byte=match word{0=>0,1=>1,_=>{let error=Error::new(ErrorCode::CandidateRejected);return Err(error);}};
        operation=lane.append(byte);operation?;at+=1;*next=at;active=at<end;
    }let complete=at==length;Ok(complete)
}
