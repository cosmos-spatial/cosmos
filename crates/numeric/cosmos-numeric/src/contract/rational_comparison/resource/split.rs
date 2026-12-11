//! 单owner完整初始化片的受检二分，不创建第二Loan。
use cosmos_foundation::{Error,ErrorCode,Result};
use crate::NaturalCapacity;
/// 先核两份完整容量恰覆盖packed，再标准受检二分；None或长度不符IIV。
/// 不写内容、不求未经检查的容量和；返回两互斥片只借packed，O(1)且无申请/共享写。
pub(super) fn split_outputs<'out>(packed:&'out mut[u32],q_capacity:&NaturalCapacity,r_capacity:&NaturalCapacity)->Result<(&'out mut[u32],&'out mut[u32])> {
    let q_slots=q_capacity.limb_capacity(); let r_slots=r_capacity.limb_capacity(); let actual=packed.len(); let bad_q=q_slots>actual;
    if bad_q {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let tail=actual-q_slots; let bad_r=tail!=r_slots; if bad_r {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let split_view=&mut *packed; let split=split_view.split_at_mut_checked(q_slots); let pair=match split {Some(pair)=>pair,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
    let (left_product,right_product)=pair; let assembled=(left_product,right_product); Ok(assembled)
}
