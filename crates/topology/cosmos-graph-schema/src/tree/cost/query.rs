use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_foundation::checked::checked_add;
use cosmos_index::u64_index_control_cost;
use crate::directed_topology_schema_control_cost;
use super::parent::complete_parent;

/// 返回A07A+max(C05<K>,G06A)，不把本项并入既有图费用。
///
/// C05覆盖真实Source.new/len及其查询；G06A覆盖共同受检叶、布局、标量及
/// 查询。两个实际运行期子查询依次完成，任何错误原样传播；全部新帧只在
/// inline const取尺寸和聚合。最终加法受检，不可表示为容量错误。O(1)，
/// 无申请、递归、回调或共享写入；不含调用方保留、输入、载荷和平台栈/spill，
/// 不签发资源准入或树结构资格。
pub fn source_tree_schema_control_cost<K>() -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric = u64_index_control_cost::<K>();
    let e05 = numeric?;
    numeric = directed_topology_schema_control_cost();
    let g = numeric?;
    let mut checked = const { complete_parent::<K>() };
    numeric = checked.ok_or(size_error);
    let parent = numeric?;
    let larger = e05 > g;
    let child = if larger { e05 } else { g };
    checked = checked_add(parent, child);
    numeric = checked.ok_or(size_error);
    numeric
}
