use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_foundation::checked::checked_add;
use cosmos_graph_checker::{directed_topology_checker_control_cost, directed_topology_result_control_cost};
use cosmos_graph_producer::directed_topology_producer_control_cost;
use cosmos_runtime::resource_entry_control_cost;
use super::{frames, arithmetic::sum};
pub(super) const PARENT: Option<u64> = sum(&frames::parent_terms());

/// C_ops=A_ops+max(C06B,C06C,C_publish,C03E64)，包含自身完整执行帧。
///
/// 真实子链单一报价，const 辅助无运行期求值；未知/加法溢出容量错误。
/// O(1)，无申请、回调或共享写入；输入、D/Q 与新宿主父帧另计，机器栈/
/// ABI/spill 及平台内部另核。该数值不签发资源准入或几何认证。
pub fn directed_topology_operation_control_cost() -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric = directed_topology_producer_control_cost();
    let producer = numeric?;
    numeric = directed_topology_checker_control_cost();
    let checker = numeric?;
    numeric = directed_topology_result_control_cost();
    let publish = numeric?;
    numeric = resource_entry_control_cost::<u64>();
    let entry = numeric?;
    let mut checked = PARENT;
    numeric = checked.ok_or(size_error);
    let parent = numeric?;
    let mut child = producer;
    let mut larger = checker > child;
    if larger { child = checker; }
    larger = publish > child;
    if larger { child = publish; }
    larger = entry > child;
    if larger { child = entry; }
    checked = checked_add(parent, child);
    numeric = checked.ok_or(size_error);
    numeric
}
