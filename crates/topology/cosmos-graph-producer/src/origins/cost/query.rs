use cosmos_foundation::{Error,ErrorCode,Result,checked::checked_add};
use cosmos_graph_schema::directed_origins_schema_control_cost;
/// 固定来源构造完整费，八父全加，完整串行子链先成功后取max。
/// 未知或溢出拒为表示容量错误；运行O(1)、无申请/共享写。输入/owner/宿主
/// 和机器栈另核，不建立业务来源真实性或拥有发布资格。
pub fn directed_origins_producer_control_cost()->Result<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut numeric=directed_origins_schema_control_cost();let mut child=numeric?;
 let mut checked=const{super::support::mappings()};numeric=checked.ok_or(size_error);let mut candidate=numeric?;let mut larger=candidate>child;if larger{child=candidate;}
 checked=const{super::support::loans()};numeric=checked.ok_or(size_error);candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
 checked=const{super::parent::compute()};numeric=checked.ok_or(size_error);let parent=numeric?;
 checked=checked_add(parent,child);numeric=checked.ok_or(size_error);numeric
}
