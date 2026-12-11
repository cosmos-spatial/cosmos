use cosmos_foundation::{CancellationToken, Result};
use cosmos_graph_schema::{DirectedGraphSource, VertexKind, EdgeKind};
use cosmos_index::PermutationView;
use crate::common::observe;
use super::step::step;

/// 检查两个真实有限有向多重图之间的双排列端点交换律。
///
/// 前件为现有完整check_permutation产生的两双射；入口先取消，再按旧V/
/// 新V/旧E/新E核身份，即使空域也不能省。每旧边e检验新图qE(e)的源/
/// 目标分别等于qV映射的旧端点，位置均在真实新V解析后比较。错域为
/// ContractMismatch，交换律不成立为CandidateRejected，设施错误原样传。
/// 自环、平行边、孤立点及同Source自同构允许；成功不签发新版本、来源/
/// 属性迁移或拥有发布资格。精确整数，时间O(m)、控制空间O(1)，每步
/// 至多256边且先取消，空图一次空步，末步无尾观察。无申请/unsafe/回调/
/// 输入写入，共享只读；调用方保活两图、p/q和两map至返回。
pub fn check_directed_endpoint_renumbering(
    old: &DirectedGraphSource<'_>, new: &DirectedGraphSource<'_>,
    vertices: &PermutationView<'_, '_, '_, '_, VertexKind>,
    edges: &PermutationView<'_, '_, '_, '_, EdgeKind>, cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut operation = observe(cancel);
    operation?;
    let old_vertices = old.vertex_domain();
    let new_vertices = new.vertex_domain();
    operation = vertices.check_domains(old_vertices,new_vertices);
    operation?;
    let old_edges = old.edge_domain();
    let new_edges = new.edge_domain();
    operation = edges.check_domains(old_edges,new_edges);
    operation?;
    let count = old_edges.len();
    let mut next = 0u64;
    loop {
        let next_ref = &mut next;
        let stepped = step(old,new,vertices,edges,count,next_ref,cancel);
        let complete = stepped?;
        if complete { return Ok(()); }
    }
}
