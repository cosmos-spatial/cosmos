use cosmos_foundation::{CancellationState,Result};
use super::arithmetic::{to_u64,add64,sub64,mul64};
/// 非空闭地址区间；只用于本次计量，不含provenance或访问能力。
/// 子树内保持first<=last；消费者不能拼装。空范围另用None。
#[derive(Copy,Clone)]
pub(crate) struct BorrowedByteRange {
    pub(in crate::borrowed_bytes) first:u64,
    pub(in crate::borrowed_bytes) last:u64,
}
/// 整数端点受检形成；bytes=0不解释first。O(1)，无地址解引用/申请/共享写。
fn make_range(first:u64,bytes:u64)->Result<Option<BorrowedByteRange>>{
    let empty=bytes==0;
    if empty{return Ok(None);}
    let span_result=sub64(bytes,1);
    match span_result{Err(error_span)=>Err(error_span),Ok(span)=>{
        let last_result=add64(first,span);
        match last_result{Err(error_last)=>Err(error_last),Ok(last)=>Ok(Some(BorrowedByteRange{first,last}))}
    }}
}
/// 有效连续、地址不绕回切片的完整元素范围；空片不取地址。
/// 只取得安全地址整数，不恢复指针、不扫描元素；受检失败不返回部分范围。
/// O(1)时间/控制；借入期间原存储保活，无并发写或新owner。
fn slice_range<T>(values:&[T])->Result<Option<BorrowedByteRange>>{
    let count_usize=values.len();let empty=count_usize==0;
    if empty{return Ok(None);}
    let count_result=to_u64(count_usize);
    match count_result{Err(error_count)=>Err(error_count),Ok(count)=>{
        let width_usize=const{core::mem::size_of::<T>()};
        let width_result=to_u64(width_usize);
        match width_result{Err(error_width)=>Err(error_width),Ok(width)=>{
            let bytes_result=mul64(count,width);
            match bytes_result{Err(error_bytes)=>Err(error_bytes),Ok(bytes)=>{
                let pointer=values.as_ptr();let address_usize=pointer.addr();
                let address_result=to_u64(address_usize);
                match address_result{Err(error_address)=>Err(error_address),Ok(first)=>make_range(first,bytes)}
            }}
        }}
    }}
}
/// u64完整借入范围；空片为None；O(1)，不读取值或建立Source身份。
pub(crate) fn u64_slice_range(values:&[u64])->Result<Option<BorrowedByteRange>>{slice_range(values)}
/// u8完整借入范围；包含传入片的全部尾部，空片为None；O(1)，不读取值。
pub(crate) fn u8_slice_range(values:&[u8])->Result<Option<BorrowedByteRange>>{slice_range(values)}
/// 可选取消对象完整地址范围，不读取其原子状态；O(1)，无申请或并发写。
pub(crate) fn cancellation_range(state:Option<&CancellationState>)->Result<Option<BorrowedByteRange>>{
    match state{None=>Ok(None),Some(state_ref)=>{
        let width_usize=const{core::mem::size_of::<CancellationState>()};
        let width_result=to_u64(width_usize);
        match width_result{Err(error_width)=>Err(error_width),Ok(bytes)=>{
            let pointer=core::ptr::from_ref(state_ref);let address_usize=pointer.addr();
            let address_result=to_u64(address_usize);
            match address_result{Err(error_address)=>Err(error_address),Ok(first)=>make_range(first,bytes)}
        }}
    }}
}

#[cfg(test)]
mod contract{
 use super::*;
 /// 纯整数覆盖不能用非法引用构造的端点；不宣称这些地址实际可分配。
 #[test]
 fn scalar_range_endpoints(){
  let endpoints=|first,bytes|make_range(first,bytes).map(|slot|slot.map(|r|(r.first,r.last)));
  assert_eq!(endpoints(u64::MAX,0),Ok(None));
  assert_eq!(endpoints(u64::MAX,1),Ok(Some((u64::MAX,u64::MAX))));
  assert_eq!(endpoints(u64::MAX,2),Err(cosmos_foundation::Error::new(cosmos_foundation::ErrorCode::RepresentationCapacityExceeded)));
  assert_eq!(endpoints(0,u64::MAX),Ok(Some((0,u64::MAX-1))));
 }
}
