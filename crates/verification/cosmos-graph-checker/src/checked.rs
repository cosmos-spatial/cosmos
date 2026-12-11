use cosmos_graph_schema::DirectedGraphSource;
use cosmos_memory::{Frozen, SharedBuffer};
use cosmos_runtime::{BudgetedBuffer, PreparedResult};

#[path = "check.rs"]
mod check;
pub use check::check_directed_topology_csr;
mod prepare;
mod finish;
mod read;
mod cost;
pub use cost::directed_topology_result_control_cost;

/// 已完整检查、绑定当前真实 Source 的同一 Frozen 拥有值。
///
/// 私有字段仅由完整检查后的初次 handoff，或 prepare 失败的同源恢复构造。
/// 恢复不重新签发检查结论。没有复制、默认、
/// 重绑或可写载荷入口；移动保留实际存储及同一账目责任。Source 与 ledger
/// 的原生借用持续约束本值；Drop 仅沿 Frozen 回收，不签发最终发布资格。
/// 检查结论为有限有向多重图的完整稳定 CSR，保留孤立点、自环和平行边，
/// 不推导任何几何结论。额外持有空间 O(1)，不新增动态申请或共享写入。
pub struct CheckedDirectedTopology<'s, 'i, 'l> {
    source: &'s DirectedGraphSource<'i>,
    candidate: BudgetedBuffer<'l, u64, Frozen>,
}

/// 已检同一载荷的未发布共享准备；只借用 ledger，不借用 Source 或输入。
///
/// 完整 try_prepare_for 返回的 Err 仍含 Checked，必须消费分支后才能解除
/// Source 借用。无复制、默认、载荷读取、任意构造或拆解出口。默认字段析构
/// 沿 Runtime 先释放实际 D/Q，再退两笔责任；额外空间 O(1)，不签发发布。
pub struct PreparedDirectedTopology<'l> {
    owner: PreparedResult<'l, u64>,
}

/// 独立存活的只读稳定 CSR；保留全部点、边、自环、平行边及孤立点。
///
/// 仅由同一已检 Prepared 成功收口后形成，不借输入、Source、token 或 ledger；
/// 不接受原 Source 的 Position，也不声称历史生产来源。无 Clone/Copy/Default、
/// raw/可写/任意构造出口。默认字段析构沿 Memory 最终释放，无 ledger 退账。
/// 额外空间 O(1)；不推导几何、树或 Boolean 结论。
pub struct DirectedTopologyResult {
    owner: SharedBuffer<u64>,
}
