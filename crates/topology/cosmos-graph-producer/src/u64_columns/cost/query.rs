use cosmos_foundation::{Error,ErrorCode,Result,checked::checked_add};
use cosmos_graph_schema::{vertex_u64_property_control_cost,edge_u64_property_control_cost};

/// 四列借用构造的具名完整控制费用，单位字节；父帧全加、串行子链取max。
/// 所有支持来源整体成功后才投影，未知或加乘溢出为表示容量错误，O(1)，
/// 无申请/共享写。输入/输出/owner/宿主及机器栈另核，不签发布资格。
pub fn directed_u64_columns_producer_control_cost()->Result<u64>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric=vertex_u64_property_control_cost(); let mut child=numeric?;
    let mut candidate; let mut larger;
    numeric=edge_u64_property_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    let mut checked=const{super::support::mappings()};
    numeric=checked.ok_or(size_error);candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    checked=const{super::support::loans()};numeric=checked.ok_or(size_error);candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    checked=const{super::parent::compute()};numeric=checked.ok_or(size_error);let parent=numeric?;
    checked=checked_add(parent,child);numeric=checked.ok_or(size_error);numeric
}