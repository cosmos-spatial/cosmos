use crate::{ArrangementRegionBoundary, storage::{capacity_error, observe, slot}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ArrangementComponentsCapacity;
use cosmos_memory::BufferLayout;

/// 规范分割所需输出、索引暂存和精确比较幅值的独立布局。
pub struct RegionBoundaryPartitionCapacity {
    output: BufferLayout<u64>,
    indices: BufferLayout<u64>,
    workspace: BufferLayout<u32>,
    pub(super) vertices: usize,
    pub(super) edge_words: usize,
    pub(super) comparison: Option<ArrangementComponentsCapacity>,
}

impl RegionBoundaryPartitionCapacity {
    pub fn output_layout(&self) -> BufferLayout<u64> { self.output }
    pub fn indices_layout(&self) -> BufferLayout<u64> { self.indices }
    pub fn workspace_layout(&self) -> BufferLayout<u32> { self.workspace }
}

/// @brief 规划同批计算边界的规范分割布局。
/// @return 输出 5B+W 个 u64，暂存 V+2B 个 u64 及 O(L) 位精确比较幅值。
/// B 为选中子边数，W 为游走数，V 为同批细分顶点数，L 为其比较许可。
/// 规范点数不超过 B，因为每个保留点都有一条边界出边；规范边数也不超过 B。
/// 空边界不申请任何槽。调用方另计仍活跃的计算边界、几何输入和执行控制。
/// @complexity O(1) 时间和栈空间，无分配，无写入。
pub fn region_boundary_partition_capacity(
    boundary: &ArrangementRegionBoundary<'_, '_, '_, '_, '_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<RegionBoundaryPartitionCapacity> {
    observe(cancel)?;
    let skeleton = boundary.checked().material().faces().components();
    let edges = boundary.boundary_edge_count();
    let (vertices, comparison) = if edges == 0 {
        (0, None)
    } else {
        (skeleton.vertex_count(), Some(skeleton.rotation().arrangement_components_capacity()?))
    };
    let edge_words = edges.checked_mul(3).ok_or_else(capacity_error)?;
    let output = edges.checked_mul(5)
        .and_then(|slots| slots.checked_add(boundary.walk_count()))
        .ok_or_else(capacity_error)?;
    let indices = edges.checked_mul(2)
        .and_then(|slots| slots.checked_add(vertices))
        .ok_or_else(capacity_error)?;
    let workspace = match &comparison {
        Some(plan) => plan.workspace_layout(),
        None => BufferLayout::for_capacity(0)?,
    };
    Ok(RegionBoundaryPartitionCapacity {
        output: BufferLayout::for_capacity(slot(output)?)?,
        indices: BufferLayout::for_capacity(slot(indices)?)?,
        workspace,
        vertices,
        edge_words,
        comparison,
    })
}
