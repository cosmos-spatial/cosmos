//! 独立寿命读取费用；不借创建E，不访问Checker.owner。
mod frames;
mod static_support;
mod query;
mod reference;
pub(super) use query::control_cost;
pub(super) use static_support::require_lifetime_static;
/// 固定宿主精确加法；O(1)，溢出为容量错误，无申请/共享状态。
pub(super) fn add(left:u64,right:u64)->cosmos_foundation::Result<u64>{
 let checked=left.checked_add(right);match checked{Some(value)=>Ok(value),None=>{let code=cosmos_foundation::ErrorCode::RepresentationCapacityExceeded;let error=cosmos_foundation::Error::new(code);Err(error)}}
}
