use cosmos_foundation::{Error,ErrorCode,Result,checked::checked_add};
use cosmos_graph_schema::directed_reference_property_control_cost;
/// 六父AC加max(C09B,CS)，旧09B完整支配两种to_new；严格未知/溢出拒绝。
/// O(1)，无申请/共享写；不含消费者/载荷或机器栈，不签发布。
pub fn directed_reference_columns_renumbering_control_cost()->Result<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut numeric=crate::directed_endpoint_renumbering_control_cost();let mut child=numeric?;
 numeric=directed_reference_property_control_cost();let candidate=numeric?;let larger=candidate>child;if larger{child=candidate;}
 let mut checked=const{super::parent::compute()};numeric=checked.ok_or(size_error);let parent=numeric?;
 checked=checked_add(parent,child);numeric=checked.ok_or(size_error);numeric
}
