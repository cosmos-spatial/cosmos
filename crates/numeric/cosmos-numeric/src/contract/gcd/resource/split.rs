//! 完整初始化scratch的真实受检三分，分片不成为独立owner。
use cosmos_foundation::{Error,ErrorCode,Result};
use crate::NaturalCapacity;
/// 只有packed精确包含三个完整容量才成功；所有长度检查在分割前。
/// 完整Option/pair/三元返回均计费；None为IIV。O(1)，无申请/unsafe或共享写。
pub(super) fn split_scratch<'s>(packed:&'s mut[u32],scratch_capacity:&NaturalCapacity)->Result<(&'s mut[u32],&'s mut[u32],&'s mut[u32])> {
    let slots=scratch_capacity.limb_capacity(); let actual=packed.len(); let bad_first=slots>actual;
    if bad_first {return Err(Error::new(ErrorCode::InternalInvariantViolation));} let tail=actual-slots;
    let bad_second=slots>tail; if bad_second {return Err(Error::new(ErrorCode::InternalInvariantViolation));} let tail2=tail-slots;
    let bad_third=tail2!=slots; if bad_third {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let split_view1=&mut *packed; let split1=split_view1.split_at_mut_checked(slots);
    let pair1=match split1 {Some(pair1)=>pair1,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))}; let (x,tail_slice)=pair1;
    let split_view2=&mut *tail_slice; let split2=split_view2.split_at_mut_checked(slots);
    let pair2=match split2 {Some(pair2)=>pair2,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))}; let (y,r)=pair2;
    let assembled=(x,y,r); Ok(assembled)
}
