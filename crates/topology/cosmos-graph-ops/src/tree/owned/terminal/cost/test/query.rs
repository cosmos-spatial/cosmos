use cosmos_foundation::{Error,ErrorCode,Result};
/// 实际生产报价再加同源测试增量；无数组/申请或报价自举。
pub(in crate::tree::owned::terminal) fn test_creation_control_cost<K>()->Result<u64>{
 let quoted=super::super::creation_control_cost::<K>();let base=match quoted{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let added:u64=const{super::super::gate::require_supported(super::static_support::delta())};
 let checked=base.checked_add(added);
 match checked{Some(total)=>Ok(total),None=>{let code=ErrorCode::RepresentationCapacityExceeded;let error=Error::new(code);Err(error)}}
}
