use cosmos_foundation::{Error,ErrorCode,Result,checked::checked_add};
use cosmos_graph_schema::directed_topology_schema_control_cost;
/// 完整四父全和加 Schema/实际排列读取/完整 Loan 来源的串行最大链。
/// 未知、非主导未知或受检溢出均为容量错误；O(1)，无申请/共享写。
/// 只计具名受控控制工作集，不包含外部 owner/载荷或机器栈。
pub fn directed_renumbered_endpoints_producer_control_cost()->Result<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut numeric=directed_topology_schema_control_cost();let mut child=numeric?;
 let mut checked=const{super::support::mappings()};numeric=checked.ok_or(size_error);let mut candidate=numeric?;let mut larger=candidate>child;if larger{child=candidate;}
 checked=const{super::support::loans()};numeric=checked.ok_or(size_error);candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
 checked=const{super::parent::compute()};numeric=checked.ok_or(size_error);let parent=numeric?;
 checked=checked_add(parent,child);numeric=checked.ok_or(size_error);numeric
}
