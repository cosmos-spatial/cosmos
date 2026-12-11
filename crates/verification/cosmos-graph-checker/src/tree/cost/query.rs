use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_graph_schema::source_tree_schema_control_cost;
use cosmos_memory::shared_query_control_cost;
use cosmos_runtime::{two_buffer_control_cost, resource_entry_control_cost};
use super::{parent, support};

/// C07C=A07C+max(C07A,M64,E64,E8,C03E8,K07C)，单位字节。
///
/// 全部24源码父、真实查询执行及释放/退账链纳入；位图六字段完整消费，
/// 所有辅助表仅 const 求值。任一未知或受检乘加溢出均为容量错误。
/// O(1) 时间/空间，无申请或共享写；输入、动态块、宿主及机器栈另行核算。
/// K 仅需既有 Sized，不要求 Copy/Clone/Default 或 'static。
pub fn source_tree_checker_control_cost<K>() -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric = source_tree_schema_control_cost::<K>();
    let schema = numeric?;
    numeric = shared_query_control_cost::<u64>();
    let memory = numeric?;
    numeric = two_buffer_control_cost::<u64>();
    let owner64 = numeric?;
    numeric = two_buffer_control_cost::<u8>();
    let owner8 = numeric?;
    numeric = resource_entry_control_cost::<u8>();
    let entry8 = numeric?;
    let mut checked = const { parent::compute::<K>() };
    numeric = checked.ok_or(size_error);
    let parent = numeric?;
    checked = const { support::quote::<K>() };
    numeric = checked.ok_or(size_error);
    let support = numeric?;
    let combined = combine(schema, memory, owner64, owner8, entry8, parent, support);
    combined
}

/// 真实最终七实参组合；独立参数允许确定性验证最终加法溢出。
/// O(1) 时间/空间，无申请或共享状态，错误保持容量分类。
pub(super) fn combine(schema:u64,memory:u64,owner64:u64,owner8:u64,entry8:u64,parent:u64,support:u64) -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut child = schema;
    let mut larger = memory > child;
    if larger { child = memory; }
    larger = owner64 > child;
    if larger { child = owner64; }
    larger = owner8 > child;
    if larger { child = owner8; }
    larger = entry8 > child;
    if larger { child = entry8; }
    larger = support > child;
    if larger { child = support; }
    let checked = parent.checked_add(child);
    let numeric = checked.ok_or(size_error);
    numeric
}
