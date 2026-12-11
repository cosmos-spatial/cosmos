use cosmos_foundation::{Error,ErrorCode,Result,checked::checked_add};
/// 首句同源const覆盖查询自身，成功后才形成完整E；失败保留原错误。
/// O(1)，无申请/运行期费用数组；不依赖调用入口，无报价自举。
pub(in crate::tree::owned::terminal) fn creation_control_cost<K>()->Result<u64>{
 let base:u64=const{super::static_support::require_entry_cover::<K>()};
 let quoted=crate::owned_source_tree_operation_control_cost::<K>();
 let operation=match quoted{Ok(matched_operation)=>matched_operation,Err(query_error)=>return Err(query_error)};
 let checked=checked_add(base,operation);
 match checked{Some(total)=>Ok(total),None=>{let code=ErrorCode::RepresentationCapacityExceeded;let error=Error::new(code);Err(error)}}
}
