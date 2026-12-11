use cosmos_foundation::{Error, ErrorCode, Result};
/// 精确usize转换；无截断，无法表示为容量错误；O(1)，无申请/共享写。
pub(in crate::borrowed_bytes) fn to_u64(input: usize) -> Result<u64> {
    let candidate=cosmos_foundation::checked::checked_usize_to_u64(input);
    match candidate { Some(converted)=>Ok(converted),None=>{let code=ErrorCode::RepresentationCapacityExceeded;let error=Error::new(code);Err(error)} }
}
/// 精确加法；溢出为容量错误；O(1)，无资源或并发状态。
pub(in crate::borrowed_bytes) fn add64(left:u64,right:u64)->Result<u64>{
    let candidate=cosmos_foundation::checked::checked_add(left,right);
    match candidate{Some(value)=>Ok(value),None=>{let code=ErrorCode::RepresentationCapacityExceeded;let error=Error::new(code);Err(error)}}
}
/// 精确减法；负值为容量错误；O(1)，无资源或并发状态。
pub(in crate::borrowed_bytes) fn sub64(left:u64,right:u64)->Result<u64>{
    let candidate=cosmos_foundation::checked::checked_sub(left,right);
    match candidate{Some(value)=>Ok(value),None=>{let code=ErrorCode::RepresentationCapacityExceeded;let error=Error::new(code);Err(error)}}
}
/// 精确乘法；溢出为容量错误；O(1)，无资源或并发状态。
pub(in crate::borrowed_bytes) fn mul64(left:u64,right:u64)->Result<u64>{
    let candidate=cosmos_foundation::checked::checked_mul(left,right);
    match candidate{Some(value)=>Ok(value),None=>{let code=ErrorCode::RepresentationCapacityExceeded;let error=Error::new(code);Err(error)}}
}
