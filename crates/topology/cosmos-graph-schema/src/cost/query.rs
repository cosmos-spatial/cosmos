use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_index::u64_schema_support_costs;
use crate::{VertexKind, EdgeKind};
use super::chains::quote;

const CONTROL_COST: Option<u64> = quote(u64_schema_support_costs::<VertexKind, EdgeKind>());

/// 查询有向图 Source/Layout/Candidate 操作及该查询自身的控制上界。
/// 源树操作另用 source_tree_schema_control_cost。
///
/// 单位为字节，每个完整新父帧加实际串行子链峰值；任一尺寸、子链或受检
/// 加乘不可表示均返回 RepresentationCapacityExceeded。运行期仅读 const，
/// 时间/控制空间 O(1)，无分配、回调、unsafe 或共享写入。完整参数、聚合
/// 返回及传播 Error 均计入，不假定优化消除槽位。本值不含调用方保留帧、
/// 实际输入/载荷、平台栈/spill，也不签发预算准入或结构认证。
pub fn directed_topology_schema_control_cost() -> Result<u64> {
    let cost = CONTROL_COST;
    match cost {
        Some(value) => Ok(value),
        None => Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    }
}
