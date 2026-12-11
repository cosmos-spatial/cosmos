use crate::storage::{capacity_error, invariant_error, observe, slot};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::BufferLayout;
use cosmos_support_checker::CheckedArrangementRegion;

/// 独立的封存输出与可复用暂存布局。
pub struct RegionBoundaryCapacity {
    output: BufferLayout<u64>,
    workspace: BufferLayout<u64>,
    pub(crate) faces: usize,
    pub(crate) edges: usize,
}

impl RegionBoundaryCapacity {
    pub fn output_layout(&self) -> BufferLayout<u64> {
        self.output
    }

    pub fn workspace_layout(&self) -> BufferLayout<u64> {
        self.workspace
    }

    /// 选中边界半边的实际数量。
    pub fn boundary_edge_count(&self) -> usize {
        self.edges
    }
}

/// @brief 规划已检同批细分的边界输出与构造暂存。
/// @return 输出 F+2B 槽，暂存 max(F,E) 槽，槽类型为 u64。B 为确切的边界半边数，
/// F 为真面数，E 为细分无向子边数。B 个游走起点槽覆盖每条边各属一个游走的上界。
/// @complexity 时间 O(E)，额外空间 O(1)。观察取消，不写入、不分配。
pub fn region_boundary_capacity(
    checked: &CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<RegionBoundaryCapacity> {
    observe(cancel)?;
    let material = checked.material();
    let faces = material.faces();
    let half_count = faces.components().half_edge_count();
    let mut boundary = 0usize;
    for half in (0..half_count).step_by(2) {
        observe(cancel)?;
        let [left, right] = material.half_edge_members(half).ok_or_else(invariant_error)?;
        boundary += usize::from(left != right);
    }
    let faces = faces.face_count();
    let output = boundary
        .checked_mul(2)
        .and_then(|slots| slots.checked_add(faces))
        .ok_or_else(capacity_error)?;
    let workspace = faces.max(half_count / 2);
    observe(cancel)?;
    Ok(RegionBoundaryCapacity {
        output: BufferLayout::for_capacity(slot(output)?)?,
        workspace: BufferLayout::for_capacity(slot(workspace)?)?,
        faces,
        edges: boundary,
    })
}
