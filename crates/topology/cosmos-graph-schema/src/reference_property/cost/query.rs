use cosmos_foundation::{Error,ErrorCode,Result,checked::checked_add};
/// 完整十五父AS加旧G；所有支持来源完整成功、未知/溢出容量拒绝。
/// O(1)/无申请/共享写；源码控制对象报价不代表机器栈、载荷或准入。
pub fn directed_reference_property_control_cost()->Result<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut numeric=crate::directed_topology_schema_control_cost();let child=numeric?;
 let mut checked=const{super::parent::compute()};numeric=checked.ok_or(size_error);let parent=numeric?;
 checked=checked_add(parent,child);numeric=checked.ok_or(size_error);numeric
}
