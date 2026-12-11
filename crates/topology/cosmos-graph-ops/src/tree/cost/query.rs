use cosmos_foundation::{Error, ErrorCode, Result, checked::checked_add};
use cosmos_graph_checker::source_tree_checker_control_cost;
use cosmos_graph_producer::source_tree_producer_control_cost;
use cosmos_runtime::resource_entry_control_cost;
use super::parent;

/// C07E=A07E+max(C07B,C07C,C03E64)，实际查询三条完整旧链。
/// 全部十父及辅助表只const求值，未知和乘加溢出为容量错误。K不加trait
/// 或静态寿命界。时间/空间O(1)，无申请、回调或共享写；输入、完整动态
/// 容量、新宿主父及机器栈另计，不签发准入或独立共享树资格。
pub fn source_tree_build_checked_control_cost<K>() -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric = source_tree_producer_control_cost::<K>();
    let producer = numeric?;
    numeric = source_tree_checker_control_cost::<K>();
    let checker = numeric?;
    numeric = resource_entry_control_cost::<u64>();
    let entry = numeric?;
    let checked = const { parent::compute::<K>() };
    numeric = checked.ok_or(size_error);
    let parent = numeric?;
    let combined = combine(producer, checker, entry, parent);
    combined
}

/// 可独立传参的实际最终组合接缝，O(1)，受检溢出不饱和、无申请。
pub(super) fn combine(producer: u64, checker: u64, entry: u64, parent: u64) -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut child = producer;
    let mut larger = checker > child;
    if larger { child = checker; }
    larger = entry > child;
    if larger { child = entry; }
    let checked = checked_add(parent, child);
    let numeric = checked.ok_or(size_error);
    numeric
}
