//! 输出同owner完整初始化片的标准受检二分；不创建额外Loan。
use cosmos_foundation::{Error,ErrorCode,Result};
use crate::NaturalCapacity;
/// 先核S/R完整容量恰覆盖packed，再受检二分；长度不符或None为IIV。
/// 返回两互斥片只借packed，不写内容或申请；O(1)时间/空间，无共享可写状态。
pub(super) fn split_sqrt_outputs<'out>(packed:&'out mut[u32],s_capacity:&NaturalCapacity,r_capacity:&NaturalCapacity)->Result<(&'out mut[u32],&'out mut[u32])> {
    let s_slots=s_capacity.limb_capacity(); let r_slots=r_capacity.limb_capacity(); let actual=packed.len(); let bad_root=s_slots>actual; if bad_root {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=actual-s_slots; let bad_remainder=remaining!=r_slots; if bad_remainder {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let split_input=&mut *packed; let partitioned=split_input.split_at_mut_checked(s_slots); let parts=match partitioned {Some(parts)=>parts,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
    let (root,remainder)=parts; let assembled=(root,remainder); Ok(assembled)
}
