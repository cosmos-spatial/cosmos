use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_graph_schema::{DirectedGraphSource, TopologyCsrCandidateView};
use cosmos_memory::Frozen;
use cosmos_runtime::BudgetedBuffer;
use crate::{common::observe, offsets::offsets_loop, rows::rows_loop};
use super::CheckedDirectedTopology;

/// 独立检查完整 Frozen CSR，成功移交同一拥有值，失败返回原 Frozen。
///
/// 声明域为有限有向多重图，允许空图、孤立点、自环和平行边。Source 与
/// Frozen 在检查期间不可变；shape、全部偏移、全部 m 槽的边域、真实端点、
/// 行归属和严格边号顺序均成功后，才在最后一次取消观察后构造已检值。
/// m 槽加真实行归属及严格递增推出有限同基数单射，故每条输入边恰一次。
/// 取消返回 Cancelled，坏候选返回 CandidateRejected，其余设施错误原样
/// 传播；已确认错误不被迟到取消覆盖。失败不复制或释放传入 owner。
/// 时间 O(n+m)，额外控制空间 O(1)，每步最多 256 个边界或入行/边事件；
/// 无动态申请、回调或共享写入，不使用 Producer，不签发最终发布资格。
pub fn check_directed_topology_csr<'s, 'i, 'l>(
    source: &'s DirectedGraphSource<'i>,
    candidate: BudgetedBuffer<'l, u64, Frozen>,
    token: CancellationToken<'_>,
) -> core::result::Result<CheckedDirectedTopology<'s, 'i, 'l>, (Error, BudgetedBuffer<'l, u64, Frozen>)> {
    let verified = {
        let borrowed = &candidate;
        verify_frozen(source, borrowed, token)
    };
    if let Err(error) = verified {
        let failure = (error, candidate);
        return Err(failure);
    }
    let handed = handoff_checked(source, candidate, token);
    handed
}

/// 初次已检签发点；仅由完整 verify 成功分支调用。prepare 失败只恢复原值。
///
/// 最后观察取消，失败原样交还候选；成功字面量构造后无可失败业务及第二次
/// 取消观察。O(1)，不申请、复制、发布、重新计费或改变 Frozen 清理责任。
fn handoff_checked<'s, 'i, 'l>(
    source: &'s DirectedGraphSource<'i>,
    candidate: BudgetedBuffer<'l, u64, Frozen>,
    token: CancellationToken<'_>,
) -> core::result::Result<CheckedDirectedTopology<'s, 'i, 'l>, (Error, BudgetedBuffer<'l, u64, Frozen>)> {
    let observed = observe(token);
    if let Err(error) = observed {
        let failure = (error, candidate);
        return Err(failure);
    }
    let assembled = CheckedDirectedTopology { source, candidate };
    Ok(assembled)
}

/// 完整只读 worker；全部借用在返回后结束，随后才能移动同一 Frozen。
///
/// 首先观察取消并解码精确 shape，再全扫偏移及邻接；不跳过尾部或空行。
/// 输入保持，错误不签发已检值。O(n+m)/O(1)，无申请或共享写入。
fn verify_frozen(source: &DirectedGraphSource<'_>, candidate: &BudgetedBuffer<'_, u64, Frozen>, token: CancellationToken<'_>) -> Result<()> {
    let mut operation = observe(token);
    operation?;
    let packed = candidate.as_slice();
    let decoded = TopologyCsrCandidateView::from_packed(source, packed, token);
    let view = decoded?;
    let vertices = source.vertex_domain();
    let edges = source.edge_domain();
    let n = vertices.len();
    let m = edges.len();
    let view_ref = &view;
    operation = offsets_loop(view_ref, n, m, token);
    operation?;
    operation = rows_loop(source, view_ref, n, m, token);
    operation?;
    Ok(())
}

#[cfg(test)]
#[path = "check_contract.rs"]
mod contract;
