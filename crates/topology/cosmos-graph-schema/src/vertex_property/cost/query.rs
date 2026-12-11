use cosmos_foundation::{Error, ErrorCode, Result, checked::checked_add};
use crate::directed_topology_schema_control_cost;
use super::parent::complete_parent;

/// 查询两顶点属性视图的完整控制费用C_property=A14+G，单位字节。
///
/// 十四父帧在inline const中受检求和；G覆盖真实Source取域、Domain/同型
/// ptr::eq、common及标量链和G查询执行。本查询自己的完整父帧也属于A14。
/// 运行期先执行G查询，任何错误原样传播；未知、尺寸或最终加法不可表示均
/// 为RepresentationCapacityExceeded，不截断、饱和或将未知当零。
/// O(1)，无申请、回调或共享写；不含消费者保留、输入/载荷和平台栈/spill，
/// 不建立资源准入、来源历史或结构Checker资格，也不改变旧G报价。
pub fn vertex_u64_property_control_cost() -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric = directed_topology_schema_control_cost();
    let child = numeric?;
    let mut checked = const { complete_parent() };
    numeric = checked.ok_or(size_error);
    let parent = numeric?;
    checked = checked_add(parent, child);
    numeric = checked.ok_or(size_error);
    numeric
}
