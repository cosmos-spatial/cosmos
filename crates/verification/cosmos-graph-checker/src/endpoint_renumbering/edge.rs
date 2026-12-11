use cosmos_foundation::Result;
use cosmos_graph_schema::{DirectedGraphSource, VertexKind, EdgeKind};
use cosmos_index::PermutationView;
use super::compare::compare_endpoint;

/// 以旧到新q方向检查单边两端；前件是旧index<count及四域绑定。
/// 真实E定位/映射后，分别读取旧端点、qV期望和新端点；不共享Producer
/// 派生路径或只比裸数字。合法域中的不保持返回CandidateRejected，其余
/// 错误原样传播。精确整数，O(1)时间/控制，无取消轮询、申请或共享写。
pub(super) fn check_edge(old: &DirectedGraphSource<'_>, new: &DirectedGraphSource<'_>,
    vertices: &PermutationView<'_, '_, '_, '_, VertexKind>,
    edges: &PermutationView<'_, '_, '_, '_, EdgeKind>, index: u64) -> Result<()> {
    let old_edges = old.edge_domain();
    let old_edge_result = old_edges.position(index);
    let old_edge = old_edge_result?;
    let new_edge_result = edges.to_new(old_edge);
    let new_edge = new_edge_result?;
    let new_vertices = new.vertex_domain();
    let old_source_result = old.edge_source(old_edge);
    let old_source = old_source_result?;
    let expected_source_result = vertices.to_new(old_source);
    let expected_source = expected_source_result?;
    let actual_source_result = new.edge_source(new_edge);
    let actual_source = actual_source_result?;
    let source_checked = compare_endpoint(new_vertices,expected_source,actual_source);
    source_checked?;
    let old_target_result = old.edge_target(old_edge);
    let old_target = old_target_result?;
    let expected_target_result = vertices.to_new(old_target);
    let expected_target = expected_target_result?;
    let actual_target_result = new.edge_target(new_edge);
    let actual_target = actual_target_result?;
    let target_checked = compare_endpoint(new_vertices,expected_target,actual_target);
    target_checked?;
    Ok(())
}
