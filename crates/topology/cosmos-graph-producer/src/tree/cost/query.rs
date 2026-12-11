use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_foundation::checked::checked_add;
use cosmos_graph_schema::source_tree_schema_control_cost;
use crate::directed_topology_producer_control_cost;
use super::parent::complete_parent;

/// 返回C07B=A07B+max(C07A<K>,C06B)，不把新tree并入旧C06B。
///
/// 五个完整父帧尺寸和聚合只在inline const求值；两项旧查询均在运行期
/// 实际执行，任一失败原样传播，不能因其非主导而忽略。C07A含真实布局
/// 和C05的Source.len、Loan容量/缩短/长度/追加；C06B含Producer实际
/// observe/to_u64及scalar支持与旧查询执行。最后加法不可表示为容量错误。
/// 时间/控制O(1)，无动态申请、回调、递归或共享写入；调用方保留、输入、
/// 输出完整申请及平台栈/ABI/spill另计，不签发准入、Checker或发布资格。
pub fn source_tree_producer_control_cost<K>() -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric = source_tree_schema_control_cost::<K>();
    let schema = numeric?;
    numeric = directed_topology_producer_control_cost();
    let csr = numeric?;
    let mut checked = const { complete_parent::<K>() };
    numeric = checked.ok_or(size_error);
    let parent = numeric?;
    let larger = schema > csr;
    let child = if larger { schema } else { csr };
    checked = checked_add(parent, child);
    numeric = checked.ok_or(size_error);
    numeric
}
