use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_foundation::checked::checked_add;
use cosmos_runtime::shared_result_control_cost;
use super::{frames, support::SUPPORT, arithmetic::sum};
pub(super) const PARENT: Option<u64> = sum(&frames::parent_terms());

/// C_publish=A_publish+max(E03D,K_publish)，包括自身完整执行帧。
///
/// 真实新父链、Source 指针比较、最终观察、读取及标准 drop 分别计入；
/// E03D 覆盖不复制的 prepare/finish/SharedBuffer 读取与释放链。Q03D 来自
/// 06D0，Q03B 只取 05D 真实投影。全部辅助在 const 求值；未知、溢出拒绝。
/// O(1)，无申请或共享写入；D/Q、输入和新宿主另计，平台/机器栈另核。
pub fn directed_topology_result_control_cost() -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric = shared_result_control_cost::<u64>();
    let e03d = numeric?;
    let mut checked = PARENT;
    numeric = checked.ok_or(size_error);
    let parent = numeric?;
    checked = SUPPORT;
    numeric = checked.ok_or(size_error);
    let support = numeric?;
    let mut child = e03d;
    let larger = support > child;
    if larger { child = support; }
    checked = checked_add(parent, child);
    numeric = checked.ok_or(size_error);
    numeric
}
