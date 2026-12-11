use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_foundation::checked::checked_add;
use cosmos_graph_schema::{VertexKind, EdgeKind, directed_topology_schema_control_cost};
use cosmos_index::u64_schema_support_costs;
use cosmos_memory::{shared_query_control_cost, shared_query_planning_control_cost};
use cosmos_runtime::two_buffer_control_cost;
use super::{frames, support, arithmetic::sum};

pub(super) const LOCAL_PARENT: Option<u64> = sum(&frames::parent_terms());
pub(super) const SUPPORT: Option<u64> = support::compute(
    u64_schema_support_costs::<VertexKind,EdgeKind>(), shared_query_planning_control_cost(), frames::ptr_eq());

/// C06C=A+max(G,M,E64,K)，含完整查询/combine、Frozen外包装及释放父接口。
///
/// A 为全部新函数完整帧的受检和；K 使用准确既有支持投影，包含取得 M/E64
/// 的执行成本。任何未知或溢出返回容量错误，不漏掉完整 Result、错误 tuple
/// 或匹配值。不计调用方输入/载荷/新宿主帧；机器栈、ABI/spill 与 OS/CRT
/// 内部另核。O(1)，无分配或共享写入，不签发资源准入或结果发布资格。
pub fn directed_topology_checker_control_cost() -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric = directed_topology_schema_control_cost();
    let schema = numeric?;
    numeric = shared_query_control_cost::<u64>();
    let memory = numeric?;
    numeric = two_buffer_control_cost::<u64>();
    let owner = numeric?;
    let mut checked = LOCAL_PARENT;
    numeric = checked.ok_or(size_error);
    let parent = numeric?;
    checked = SUPPORT;
    numeric = checked.ok_or(size_error);
    let support = numeric?;
    let combined = combine_control_cost(parent, schema, memory, owner, support);
    combined
}

/// 完整父项加串行子链峰值；O(1)，溢出返回容量错误，无申请或共享写入。
pub(super) fn combine_control_cost(parent: u64, schema: u64, memory: u64, owner: u64, support: u64) -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut child = schema;
    let mut larger = memory > child;
    if larger { child = memory; }
    larger = owner > child;
    if larger { child = owner; }
    larger = support > child;
    if larger { child = support; }
    let checked = checked_add(parent, child);
    let numeric = checked.ok_or(size_error);
    numeric
}
