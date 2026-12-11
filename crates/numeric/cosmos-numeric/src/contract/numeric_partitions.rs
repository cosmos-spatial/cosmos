//! 完整初始化片的受检三分，不使用裸指针或unsafe。
use crate::NaturalCapacity;
use cosmos_foundation::{Error,ErrorCode,Result};
/// 已初始化packed按三个完整容量排他切分；不足空上下文IIV且不写。
/// O(1)时间/空间，无申请或共享写，返回借用仅绑定packed。
pub(crate) fn split_square_scratch<'a>(packed:&'a mut[u32],root_capacity:&NaturalCapacity,
    remainder_capacity:&NaturalCapacity,threshold_capacity:&NaturalCapacity)->Result<(&'a mut[u32],&'a mut[u32],&'a mut[u32])> {
    let s_slots=root_capacity.limb_capacity();let r_slots=remainder_capacity.limb_capacity();let c_slots=threshold_capacity.limb_capacity();
    let actual=packed.len();let bad_s=actual<s_slots;if bad_s {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let first_tail=actual-s_slots;let bad_r=first_tail<r_slots;if bad_r {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let second_tail=first_tail-r_slots;let bad_c=second_tail<c_slots;if bad_c {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let first_split_view=&mut *packed;let first_split=first_split_view.split_at_mut_checked(s_slots);
    let first_parts=match first_split {Some(parts)=>parts,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
    let (root,tail)=first_parts;let second_split_view=&mut *tail;let second_split=second_split_view.split_at_mut_checked(r_slots);
    let second_parts=match second_split {Some(parts)=>parts,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
    let (remainder,threshold)=second_parts;let assembled=(root,remainder,threshold);Ok(assembled)
}
