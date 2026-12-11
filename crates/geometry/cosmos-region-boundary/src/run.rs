use crate::{
    ArrangementRegionBoundary, RegionBoundaryStorage,
    capacity::region_boundary_capacity,
    components::label_faces,
    storage::{capacity_error, observe},
    walks::{pair_at_vertices, write_walks},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_support_checker::CheckedArrangementRegion;

/// @brief 提取已检区域的内部在左边界、闭合游走及边界两侧开集分量。
/// @pre 已检输入绑定同批真实线弧排列和一个选中输入；缓冲按同批容量预留并计量。
/// @post 每条不同成员子边仅输出内部在左的方向。游走可重访精确顶点，
/// 同一游走的左侧分量恒定，右侧分量按边读取。空材料仅有一个无界外部。
/// @return 返回只读借用；短槽在写入前返回容量错误，取消或错误均不交付结果。
/// 错误返回后可重借原槽，槽中间内容不承诺保留。
/// @complexity V 为细分顶点数，H 为细分半边数，F 为真面数。
/// 时间 O(V+H+F)，不分配。沿已检索引访问，不重新计算线弧或使用近似几何。
/// @thread_safety 无共享可写状态。成功只借已检输入及封存输出，暂存立即可以复用。
pub fn extract_region_boundary<'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v>(
    checked: &'c CheckedArrangementRegion<'s, 'm, 'f, 'a, 'n, 'd, 'v>,
    storage: RegionBoundaryStorage<'o, '_>,
    cancel: CancellationToken<'_>,
) -> Result<ArrangementRegionBoundary<'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v>> {
    let plan = region_boundary_capacity(checked, cancel)?;
    let output = storage
        .output
        .get_mut(..plan.output_layout().capacity())
        .ok_or_else(capacity_error)?;
    let work = storage
        .workspace
        .get_mut(..plan.workspace_layout().capacity())
        .ok_or_else(capacity_error)?;
    let material = checked.material();
    let (face_components, output) = output.split_at_mut(plan.faces);
    let (edges, starts) = output.split_at_mut(plan.edges);
    let (interior_end, component_count) =
        label_faces(material, face_components, &mut work[..plan.faces], cancel)?;
    let successors = &mut work[..material.faces().components().half_edge_count() / 2];
    pair_at_vertices(material, successors, cancel)?;
    let walks = write_walks(material, successors, edges, starts, cancel)?;
    observe(cancel)?;
    Ok(ArrangementRegionBoundary {
        checked,
        face_components,
        edges,
        starts: &starts[..walks],
        interior_end,
        component_count,
    })
}
