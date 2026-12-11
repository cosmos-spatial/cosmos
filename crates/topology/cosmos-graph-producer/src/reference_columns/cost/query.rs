use cosmos_foundation::{Error,ErrorCode,Result,checked::checked_add};
use cosmos_graph_schema::directed_reference_property_control_cost;
/// 六父AB加max(CS,双map六读取链,两型完整Loan投影)；严格未知/溢出拒绝。
/// O(1)，无申请/共享写；不含消费者/owner载荷或机器栈，不签发布。
pub fn directed_reference_columns_producer_control_cost()->Result<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut numeric=directed_reference_property_control_cost();let mut child=numeric?;let mut candidate;let mut larger;
 let mut checked=const{super::support::mappings()};numeric=checked.ok_or(size_error);candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
 checked=const{super::support::loans()};numeric=checked.ok_or(size_error);candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
 checked=const{super::parent::compute()};numeric=checked.ok_or(size_error);let parent=numeric?;
 checked=checked_add(parent,child);numeric=checked.ok_or(size_error);numeric
}
