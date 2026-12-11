use super::WalkStarts;
use crate::{
    region_boundary_walk_starts_capacity,
    storage::{capacity_error, observe, slot},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::BufferLayout;

/// 分量目录和有序成员的输出布局，以及可重借的精确比较暂存布局。
pub struct RegionBoundaryComponentKeysCapacity {
    pub(super) directory_slots: usize,
    output: BufferLayout<u64>,
    workspace: BufferLayout<u32>,
}

impl RegionBoundaryComponentKeysCapacity {
    pub fn output_layout(&self) -> BufferLayout<u64> {
        self.output
    }

    pub fn workspace_layout(&self) -> BufferLayout<u32> {
        self.workspace
    }
}

/// 调用方按分量键布局预留并计量的独占、已初始化存储。
pub struct RegionBoundaryComponentKeysStorage<'o, 'w> {
    pub output: &'o mut [u64],
    pub workspace: &'w mut [u32],
}

/// @brief 为真实规范游走起点规划目录、成员及精确比较暂存。
/// @return C+1 个目录槽和 W+E 个成员槽均为 `u64`，比较暂存为 O(L) 位。
/// C、W、E 分别是源分量、游走与规范边数，L 为规范边键最大有理分量位长。
/// 调用方另计同时存活的来源与执行控制。空区域仍有唯一外部的两槽目录。
/// @complexity O(C+W+E) 时间上界，O(1) 控制空间，无分配、无写入。
pub fn region_boundary_component_keys_capacity(
    starts: &WalkStarts<'_>,
    cancel: CancellationToken<'_>,
) -> Result<RegionBoundaryComponentKeysCapacity> {
    observe(cancel)?;
    let part = starts.source_partition();
    let directory_slots = part.source_boundary().holes().end.checked_add(1)
        .ok_or_else(capacity_error)?;
    let output_slots = directory_slots.checked_add(part.walk_count())
        .and_then(|slots| slots.checked_add(part.edge_count()))
        .ok_or_else(capacity_error)?;
    let output = BufferLayout::for_capacity(slot(output_slots)?)?;
    let workspace = region_boundary_walk_starts_capacity(part, cancel)?.workspace_layout();
    Ok(RegionBoundaryComponentKeysCapacity { directory_slots, output, workspace })
}
