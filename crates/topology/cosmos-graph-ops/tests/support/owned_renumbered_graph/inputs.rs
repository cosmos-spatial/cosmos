use cosmos_foundation::{CancellationState,Error,ErrorCode,Result};
/// 真实完整片长计字节，含非法尾部；大小和乘法均受检，O(1)，无申请。
pub fn column_bytes64(column:&[u64])->Result<u64>{
    let length=column.len();let element_size=core::mem::size_of::<u64>();
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut checked=cosmos_foundation::checked::checked_usize_to_u64(length);let mut numeric=checked.ok_or(size_error);let count=numeric?;
    checked=cosmos_foundation::checked::checked_usize_to_u64(element_size);numeric=checked.ok_or(size_error);let element_bytes=numeric?;
    checked=count.checked_mul(element_bytes);numeric=checked.ok_or(size_error);numeric
}
pub fn column_bytes8(column:&[u8])->Result<u64>{
    let length=column.len();let element_size=core::mem::size_of::<u8>();
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut checked=cosmos_foundation::checked::checked_usize_to_u64(length);let mut numeric=checked.ok_or(size_error);let count=numeric?;
    checked=cosmos_foundation::checked::checked_usize_to_u64(element_size);numeric=checked.ok_or(size_error);let element_bytes=numeric?;
    checked=count.checked_mul(element_bytes);numeric=checked.ok_or(size_error);numeric
}
/// 十七个非空片彼此及state本体不重叠是本具名宿主前件；不声称任意alias并集计量。
/// O(1)精确全长求和，state本体计B；不读payload、不分配，未知/溢出为容量错。
pub fn borrowed_bytes(sources:&[u64],targets:&[u64],pv:&[u64],pe:&[u64],
    vf:&[u64],vp:&[u8],vv:&[u64],ef:&[u64],ep:&[u8],ev:&[u64],
    vo:&[u64],vt:&[u64],eo:&[u64],et:&[u64],er:&[u64],rp:&[u8],rv:&[u64])->Result<u64>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let mut total=0u64;let mut bytes;let mut checked;let mut numeric;
    macro_rules! add64 {($slice:expr)=>{numeric=column_bytes64($slice);bytes=numeric?;checked=total.checked_add(bytes);numeric=checked.ok_or(size_error);total=numeric?;};}
    macro_rules! add8 {($slice:expr)=>{numeric=column_bytes8($slice);bytes=numeric?;checked=total.checked_add(bytes);numeric=checked.ok_or(size_error);total=numeric?;};}
    add64!(sources);add64!(targets);add64!(pv);add64!(pe);add64!(vf);add8!(vp);add64!(vv);
    add64!(ef);add8!(ep);add64!(ev);add64!(vo);add64!(vt);add64!(eo);add64!(et);add64!(er);add8!(rp);add64!(rv);
    let state_size=core::mem::size_of::<CancellationState>();checked=cosmos_foundation::checked::checked_usize_to_u64(state_size);numeric=checked.ok_or(size_error);let state_bytes=numeric?;
    checked=total.checked_add(state_bytes);numeric=checked.ok_or(size_error);numeric
}
