use cosmos_foundation::{Error,ErrorCode,Result};
use cosmos_foundation::checked::checked_add;
use cosmos_graph_schema::{VertexKind,EdgeKind,directed_topology_schema_control_cost};
use cosmos_index::{u64_schema_support_costs,u64_loan_write_support_costs};
use super::{paths,support};

pub(super) const PARENT_COST: Option<u64> = paths::aggregate(paths::compute());
pub(super) const SUPPORT_COST: Option<u64> = support::compute(u64_schema_support_costs::<VertexKind,EdgeKind>(),u64_loan_write_support_costs());

/// Producer 的完整字节控制报价 C06B=A+max(G,K)，包括查询自身。
///
/// G 使用 schema 当前完整查询，包含五段独占切分；A 为全部新父路径峰值，
/// K 为具名支持及标准 get_mut 接口。任一未知或受检溢出返回容量错误。
/// 时间/控制空间 O(1)，运行期只读取本项 const 和既有 schema 查询，无
/// 分配、回调或共享写入；不包含调用方帧、输入/载荷或完整平台栈/spill，
/// 不签发资源准入、图检查或发布资格。
pub fn directed_topology_producer_control_cost() -> Result<u64> {
    let size_error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric = directed_topology_schema_control_cost(); let schema = numeric?;
    let mut checked = PARENT_COST; numeric = checked.ok_or(size_error); let parent = numeric?;
    checked = SUPPORT_COST; numeric = checked.ok_or(size_error); let support = numeric?;
    let larger = support > schema;
    let child = if larger { support } else { schema };
    checked = checked_add(parent,child); numeric = checked.ok_or(size_error);
    numeric
}
