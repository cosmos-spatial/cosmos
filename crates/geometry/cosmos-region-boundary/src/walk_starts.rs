use crate::{
    CanonicalRegionBoundary,
    storage::{capacity_error, index, invariant_error, observe, slot},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::BufferLayout;
use core::cmp::Ordering;

/// 绑定实际规范分割及封存的局部偏移，每条原游走一槽。
pub struct RegionBoundaryWalkStarts<'i, 'b, 'p, 'r, 'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v> {
    partition: &'b CanonicalRegionBoundary<'p, 'r, 'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v>,
    offsets: &'i [u64],
}

impl<'b, 'p, 'r, 'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v>
    RegionBoundaryWalkStarts<'_, 'b, 'p, 'r, 'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v>
{
    /// 用原规范边号读取同批精确边、来源子边及两侧分量。
    pub fn source_partition(&self) -> &'b CanonicalRegionBoundary<'p, 'r, 'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v> {
        self.partition
    }

    /// 按原游走号和旋转后的局部位置读取原规范边号，O(1)。越界返回 `None`。
    pub fn edge_index(&self, walk: usize, position: usize) -> Option<usize> {
        let offset = index(*self.offsets.get(walk)?).ok()?;
        let range = self.partition.walk(walk)?.edges;
        let len = range.len();
        if position >= len {
            return None;
        }
        // 先按循环尾段长度选分支，避免直接计算可能溢出的 offset + position。
        let tail_len = len.checked_sub(offset)?;
        let original_position = if position < tail_len {
            offset + position
        } else {
            position - tail_len
        };
        range.start.checked_add(original_position)
    }
}

/// 游走起点输出及精确比较工作区的布局。
pub struct RegionBoundaryWalkStartsCapacity {
    output: BufferLayout<u64>,
    workspace: BufferLayout<u32>,
}

impl RegionBoundaryWalkStartsCapacity {
    pub fn output_layout(&self) -> BufferLayout<u64> { self.output }
    pub fn workspace_layout(&self) -> BufferLayout<u32> { self.workspace }
}

/// 调用方按 `region_boundary_walk_starts_capacity` 预留并计量的独占、已初始化存储。
pub struct RegionBoundaryWalkStartsStorage<'i, 'w> {
    pub output: &'i mut [u64],
    pub workspace: &'w mut [u32],
}

/// @brief 规划同批游走规范起点的输出和一份可复用的比较工作区。
/// @return W 条游走占 W 个 `u64`，比较暂存 O(L) 位，空批次两份布局均为零槽。
/// L 为规范边键的最大有理分量位长。调用方另计仍活跃的分割、输入和执行控制。
/// @complexity E 为规范边数，时间 O(E+W)，控制空间 O(1)，无分配、无写入。
pub fn region_boundary_walk_starts_capacity(
    partition: &CanonicalRegionBoundary<'_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<RegionBoundaryWalkStartsCapacity> {
    observe(cancel)?;
    let mut workspace_words = 0;
    // 同型两键的各阶段取两侧对应位长的最大值，异型按类型排序用零槽。
    // 同一边的自身比较布局取最大后，足以覆盖整批的任意一对键。
    for edge in 0..partition.edge_count() {
        observe(cancel)?;
        let key = partition.edge_key(edge).ok_or_else(invariant_error)?;
        let layout = key.comparison_workspace_layout(&key, cancel)?;
        workspace_words = workspace_words.max(layout.capacity());
    }
    observe(cancel)?;
    Ok(RegionBoundaryWalkStartsCapacity {
        output: BufferLayout::for_capacity(slot(partition.walk_count())?)?,
        workspace: BufferLayout::for_capacity(slot(workspace_words)?)?,
    })
}

/// @brief 按规范 01 §4.8 为每条闭合游走选取字典序最小移位的起点。
/// @pre 输入为已检规范分割，每条游走非空，每条完整有向几何边恰出现一次。
/// 各缓冲独占，按本批容量布局准备。
/// @post 每条游走保留原身份、方向和后继。局部位置映射回原边号，逐边两侧归属
/// 随原边读取。内切等重复顶点通过完整精确边键区分，整批借同一规范分割。
/// @return 入口先观察取消，任一短缓冲在写入前失败。执行中的失败不封存视图，
/// 调用方可重借缓冲。空分割返回空视图。
/// @complexity E 为规范边数，W 为游走数，L 为边键最大有理分量位长。共 E−W 次
/// 精确比较，时间 O(W+E L³)，输出 W 槽，比较暂存 O(L) 位，无分配。
/// @thread_safety 无共享写状态。视图只借实际分割与封存偏移，暂存返回即能复用。
pub fn select_region_boundary_walk_starts<'i, 'b, 'p, 'r, 'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v>(
    partition: &'b CanonicalRegionBoundary<'p, 'r, 'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v>,
    storage: RegionBoundaryWalkStartsStorage<'i, '_>,
    cancel: CancellationToken<'_>,
) -> Result<RegionBoundaryWalkStarts<'i, 'b, 'p, 'r, 'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v>> {
    let plan = region_boundary_walk_starts_capacity(partition, cancel)?;
    let offsets = storage.output.get_mut(..plan.output_layout().capacity()).ok_or_else(capacity_error)?;
    let workspace = storage.workspace.get_mut(..plan.workspace_layout().capacity()).ok_or_else(capacity_error)?;
    for (walk, offset) in offsets.iter_mut().enumerate() {
        observe(cancel)?;
        let range = partition.walk(walk).ok_or_else(invariant_error)?.edges;
        let origin = range.start;
        let mut edges = range;
        let mut first = edges.next().ok_or_else(invariant_error)?;
        let mut smallest = partition.edge_key(first).ok_or_else(invariant_error)?;
        // 各移位首键唯一，最小首键已决定最小循环序列。
        for edge in edges {
            let key = partition.edge_key(edge).ok_or_else(invariant_error)?;
            if key.compare(&smallest, workspace, cancel)? == Ordering::Less {
                first = edge;
                smallest = key;
            }
        }
        *offset = slot(first - origin)?;
    }
    observe(cancel)?;
    Ok(RegionBoundaryWalkStarts { partition, offsets })
}
