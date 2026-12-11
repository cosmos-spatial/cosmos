use cosmos_foundation::{Error, ErrorCode, Result, checked::checked_add};
use cosmos_graph_schema::source_tree_schema_control_cost;
use cosmos_memory::shared_query_control_cost;
use super::{parent, support};

/// C07D=A07D+max(C07A,M64,K07D)，单位字节；不包含树检查/资源入口。
///
/// 全部11完整父、枚举/Result及真实旧查询执行均计入；None与溢出为容量
/// 错误。K不加Copy/Clone/Default或静态界。时间/空间O(1)，无申请或共享
/// 写；仅覆盖独立常数读取，完整调用持有/批量取消与机器栈另按具名合同核验。
pub fn source_tree_read_control_cost<K>() -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric = source_tree_schema_control_cost::<K>();
    let schema = numeric?;
    numeric = shared_query_control_cost::<u64>();
    let memory = numeric?;
    let mut checked = const { parent::compute::<K>() };
    numeric = checked.ok_or(size_error);
    let parent = numeric?;
    checked = const { support::quote::<K>() };
    numeric = checked.ok_or(size_error);
    let support = numeric?;
    let combined = combine(schema, memory, parent, support);
    combined
}

/// 实际查询最终组合接缝；O(1)，最终受检加法溢出保持容量错误，无申请。
pub(super) fn combine(schema: u64, memory: u64, parent: u64, support: u64) -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut child = schema;
    let mut larger = memory > child;
    if larger { child = memory; }
    larger = support > child;
    if larger { child = support; }
    let checked = checked_add(parent, child);
    let numeric = checked.ok_or(size_error);
    numeric
}
