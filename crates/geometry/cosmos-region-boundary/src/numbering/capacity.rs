use crate::{
    RegionBoundaryComponentKeys, partition::point_bits,
    region_boundary_walk_starts_capacity,
    storage::{capacity_error, invariant_error, observe, slot},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{QuadraticComparisonCapacity, quadratic_comparison_capacity};

/// 四层双向编号、逐边游走归属及精确比较暂存的布局。
pub struct RegionBoundaryNumberingCapacity {
    pub(super) map_slots: [usize; 4],
    pub(super) point_comparison: Option<QuadraticComparisonCapacity>,
    output: BufferLayout<u64>,
    workspace: BufferLayout<u32>,
}

impl RegionBoundaryNumberingCapacity {
    pub fn output_layout(&self) -> BufferLayout<u64> { self.output }
    pub fn workspace_layout(&self) -> BufferLayout<u32> { self.workspace }
}

/// 调用方按同批布局预留并计量的独占、已初始化缓冲。
pub struct RegionBoundaryNumberingStorage<'o, 'w> {
    pub output: &'o mut [u64],
    pub workspace: &'w mut [u32],
}

/// @brief 从实际绑定来源规划编号输出与点、边比较暂存。
/// @return P、E、W、C 分别为规范点、边、游走和分量数。输出包含
/// `2P+3E+2W+2C` 个 `u64` 槽。比较暂存取点、边布局的较大者。
/// 点比较许可覆盖全批点实际有理分子、分母的最大位长，含原始及构造点。
/// 空区域需要两个外部映射槽，比较暂存为零。调用方另计同时活跃的来源与执行控制。
/// @complexity O(P+E) 时间，O(1) 控制空间，无分配、无写入。
pub fn region_boundary_numbering_capacity(
    keys: &RegionBoundaryComponentKeys<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<RegionBoundaryNumberingCapacity> {
    observe(cancel)?;
    let part = keys.source_walk_starts().source_partition();
    let counts = [part.point_count(), part.edge_count(), part.walk_count(), keys.component_count()];
    let mut map_slots = [0; 4];
    let mut total = part.edge_count();
    for (slots, count) in map_slots.iter_mut().zip(counts) {
        *slots = count.checked_mul(2).ok_or_else(capacity_error)?;
        total = total.checked_add(*slots).ok_or_else(capacity_error)?;
    }
    let output = BufferLayout::for_capacity(slot(total)?)?;

    let mut bits = 1;
    for source in 0..part.point_count() {
        observe(cancel)?;
        let point = part.point(source).ok_or_else(invariant_error)?;
        bits = bits.max(point_bits(&point));
    }
    let point_comparison = if part.point_count() == 0 {
        None
    } else {
        Some(quadratic_comparison_capacity(bits)?)
    };
    let point_words = point_comparison.as_ref().map_or(0, |cap| cap.amplitude_layout().capacity());
    let edge_words = region_boundary_walk_starts_capacity(part, cancel)?.workspace_layout().capacity();
    let workspace = BufferLayout::for_capacity(slot(point_words.max(edge_words))?)?;
    Ok(RegionBoundaryNumberingCapacity { map_slots, point_comparison, output, workspace })
}
