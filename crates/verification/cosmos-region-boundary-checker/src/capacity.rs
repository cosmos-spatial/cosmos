use crate::{error::{capacity_error, observe, rejected}, source::{CheckedRegion, Source}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{QuadraticComparisonCapacity, quadratic_comparison_capacity};
use cosmos_memory::BufferLayout;
use cosmos_region_boundary::RegionBoundaryNumbering;

/// 按已检域约束的索引和幅值暂存。成功凭据不借用这些区域。
pub struct RegionBoundaryCheckCapacity {
    pub(super) comparison: Option<QuadraticComparisonCapacity>,
    indices: BufferLayout<u64>,
    workspace: BufferLayout<u32>,
}

impl RegionBoundaryCheckCapacity {
    pub fn indices_layout(&self) -> BufferLayout<u64> { self.indices }
    pub fn workspace_layout(&self) -> BufferLayout<u32> { self.workspace }
}

/// 调用方预留并计量的独占、已初始化工作区。
pub struct RegionBoundaryCheckStorage<'w> {
    pub indices: &'w mut [u64],
    pub workspace: &'w mut [u32],
}

/// @brief 按已检骨架和实际候选规划独立检查的暂存布局。
/// @return V 个顶点、H 条半边及 F 个真面使用 `V+2F+H/2+max(F,H/2)` 个索引槽。
/// 幅值暂存取已检细分点、载体比较以及各候选边键所需的最大值。绑定失败或坏目录返回候选拒绝。
/// @complexity V 个细分点、A 条原子边及 E 条候选边用 O(V+A+E) 时间及 O(1) 控制空间，无分配、无写入。
pub fn region_boundary_check_capacity<'s>(
    checked: &CheckedRegion<'s>,
    candidate: &RegionBoundaryNumbering<'s, '_>,
    cancel: CancellationToken<'_>,
) -> Result<RegionBoundaryCheckCapacity> {
    observe(cancel)?;
    plan(&Source::bind(checked, candidate)?, cancel)
}

pub(super) fn plan(source: &Source<'_, '_, '_>, cancel: CancellationToken<'_>) -> Result<RegionBoundaryCheckCapacity> {
    let faces = source.material.faces();
    let skeleton = faces.components();
    let subedges = skeleton.half_edge_count() / 2;
    let face_count = faces.face_count();
    let count = face_count.checked_mul(2)
        .and_then(|sum| sum.checked_add(subedges))
        .and_then(|sum| sum.checked_add(face_count.max(subedges)))
        .and_then(|sum| sum.checked_add(skeleton.vertex_count()))
        .ok_or_else(capacity_error)?;
    let comparison = if source.candidate.edge_count() > 0 || source.candidate.point_count() > 0 {
        // 候选点和载体通过同一骨架的目录借出。逐键布局仍负责坏目录及键的独立暂存前件。
        Some(quadratic_comparison_capacity(skeleton.subdivision_input_bits(cancel)?)?)
    } else {
        None
    };
    let mut words = comparison.as_ref().map_or(0, |plan| plan.amplitude_layout().capacity());
    // 同型键比较分阶段取双方位长的最大值。因此两个自身比较布局的较大者覆盖任意一对。
    for edge in 0..source.candidate.edge_count() {
        observe(cancel)?;
        let key = source.partition.edge_key(edge).ok_or_else(rejected)?;
        words = words.max(key.comparison_workspace_layout(&key, cancel)?.capacity());
    }
    observe(cancel)?;
    Ok(RegionBoundaryCheckCapacity {
        comparison,
        indices: BufferLayout::for_capacity(u64::try_from(count).map_err(|_| capacity_error())?)?,
        workspace: BufferLayout::for_capacity(u64::try_from(words).map_err(|_| capacity_error())?)?,
    })
}
