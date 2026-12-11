use cosmos_foundation::{Error, ErrorCode, Result, checked::checked_add};
use cosmos_graph_schema::directed_topology_schema_control_cost;
use super::{parent, support};

/// 两已存在图的端点保持检查及本查询的固定控制报价，单位字节。
///
/// C=五完整父全和+max(G,两种排列的两读取链)。G覆盖真实Source/Domain/
/// 取消及受检算术，投影先完整成功再读取；不借历史四owner存活槽。全部
/// 尺寸/加乘未知或溢出均容量错误，O(1)时间/空间，无申请/共享写。输入、
/// p/q、owner、宿主父及机器栈另核；本报价不签发身份或发布资格。
pub fn directed_endpoint_renumbering_control_cost() -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric = directed_topology_schema_control_cost();
    let schema = numeric?;
    let mut checked = const { parent::compute() };
    numeric = checked.ok_or(size_error);
    let parent = numeric?;
    checked = const { support::quote() };
    numeric = checked.ok_or(size_error);
    let mappings = numeric?;
    let larger = mappings > schema;
    let child = if larger { mappings } else { schema };
    checked = checked_add(parent,child);
    numeric = checked.ok_or(size_error);
    numeric
}
