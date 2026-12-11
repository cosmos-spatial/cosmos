use super::{
    capacity::region_boundary_partition_capacity, incidence::mark_vertices,
    result::CanonicalRegionBoundary, walks::{number_vertices, write_walks},
};
use crate::{ArrangementRegionBoundary, storage::{capacity_error, observe}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::SupportPredicates;

/// 调用方按 `region_boundary_partition_capacity` 预留并计量的独占、已初始化存储。
pub struct RegionBoundaryPartitionStorage<'p, 'w> {
    pub output: &'p mut [u64],
    pub indices: &'w mut [u64],
    pub workspace: &'w mut [u32],
}

/// @brief 按规范 01 §4.9 从选中的解析边界生成必要顶点、规范边和闭游走。
/// @pre 输入由同批已检区域提取，包含全部有向子边及左右分量。各缓冲独占并按
/// 本批容量预检。已检细分内每个圆子边的开间横坐标严格单调。
/// @post 每条规范边连接两个不同的精确点，保留圆周区间方向、两侧分量及完整子边序列。
/// 顶点集合恰为必要点与结果完整圆周的左右极值之并。空边界返回空分割。
/// @return 短槽在任一写入前失败。取消、几何或资源错误均无成功结果，暂存可重借。
/// @complexity B 为选中子边数，V 为细分顶点总数，L 为同批比较许可。时间
/// O(V + B log(B+1) L³)，索引与输出空间 O(V+B)，比较幅值 O(L) 位，无分配。
/// @thread_safety 无共享写状态。只读结果借源边界与封存输出，工作区返回后可立即复用。
pub fn partition_region_boundary<'p, 'r, 'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v>(
    boundary: &'r ArrangementRegionBoundary<'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v>,
    storage: RegionBoundaryPartitionStorage<'p, '_>,
    cancel: CancellationToken<'_>,
) -> Result<CanonicalRegionBoundary<'p, 'r, 'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v>> {
    let plan = region_boundary_partition_capacity(boundary, cancel)?;
    let output = storage.output.get_mut(..plan.output_layout().capacity()).ok_or_else(capacity_error)?;
    let indices = storage.indices.get_mut(..plan.indices_layout().capacity()).ok_or_else(capacity_error)?;
    let workspace = storage.workspace.get_mut(..plan.workspace_layout().capacity()).ok_or_else(capacity_error)?;
    let count = boundary.boundary_edge_count();
    let (vertices, output) = output.split_at_mut(count);
    let (edges, output) = output.split_at_mut(plan.edge_words);
    let edges = edges.as_chunks_mut::<3>().0;
    let (pieces, walks) = output.split_at_mut(count);
    let (marks, germs) = indices.split_at_mut(plan.vertices);

    if let Some(comparison) = &plan.comparison {
        let mut predicates = SupportPredicates::new(workspace, comparison.comparison_capacity(), cancel)?;
        mark_vertices(boundary, marks, germs, &mut predicates, cancel)?;
    }
    let vertex_count = number_vertices(marks, vertices, cancel)?;
    let edge_count = write_walks(boundary, marks, edges, pieces, walks, cancel)?;
    observe(cancel)?;
    Ok(CanonicalRegionBoundary {
        boundary,
        vertices: &vertices[..vertex_count],
        edges: &edges[..edge_count],
        pieces,
        walks,
    })
}
