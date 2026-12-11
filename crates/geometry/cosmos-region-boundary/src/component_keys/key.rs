use super::WalkStarts;
use crate::{
    RegionComponentKind,
    storage::{capacity_error, index, invariant_error, observe},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::BufferLayout;
use core::cmp::Ordering;

/// 借用实际规范起点与封存成员的单一分量键。种类和成员均从绑定来源取得。
pub struct RegionBoundaryComponentKey<'s, 'o> {
    starts: &'s WalkStarts<'s>,
    kind: RegionComponentKind,
    members: &'o [u64],
    comparison: BufferLayout<u32>,
}

impl<'s, 'o> RegionBoundaryComponentKey<'s, 'o> {
    pub(super) fn seal(
        starts: &'s WalkStarts<'s>,
        kind: RegionComponentKind,
        members: &'o [u64],
        comparison: BufferLayout<u32>,
    ) -> Self {
        Self { starts, kind, members, comparison }
    }

    pub fn source_walk_starts(&self) -> &'s WalkStarts<'s> {
        self.starts
    }

    pub fn kind(&self) -> RegionComponentKind {
        self.kind
    }

    pub fn member_count(&self) -> usize {
        self.members.len()
    }

    /// 读有序成员的本批游走号（内部）或规范边号（孔及外部），O(1)。
    /// 用绑定的规范起点和分割解释该编号。越界返回 `None`。
    pub fn member(&self, position: usize) -> Option<usize> {
        index(*self.members.get(position)?).ok()
    }

    /// @brief 规划两键比较的独占 `u32` 暂存。异种或任一成员集为空需要零槽。
    /// @pre 两批使用相同坐标系、单位和规范规则。
    /// @return 取双方构建时的批内比较上界中较大者，可覆盖任意实际配对。
    /// 同侧配对的布局对参与比较的有理分量位长单调，因此无需重扫两批边。
    /// @complexity O(1) 时间和控制空间，无分配或写入。
    pub fn comparison_workspace_layout(
        &self,
        other: &RegionBoundaryComponentKey<'_, '_>,
        cancel: CancellationToken<'_>,
    ) -> Result<BufferLayout<u32>> {
        observe(cancel)?;
        if self.kind != other.kind || self.members.is_empty() || other.members.is_empty() {
            BufferLayout::for_capacity(0)
        } else if self.comparison.capacity() >= other.comparison.capacity() {
            Ok(self.comparison)
        } else {
            Ok(other.comparison)
        }
    }

    /// @brief 精确比较两键，同种按几何字典序，异种返回 `Ok(None)` 表示身份不同。
    /// 内部分量比较有序的完整游走序列，每条游走从其规范起点比较完整边序列。
    /// 补集分量比较有序右邻边。每层均在完整共有前缀相等后比较长度。
    /// @pre 同一坐标系、单位和规范规则。暂存按双方布局准备且独占。
    /// @return `Ok(Some(Equal))` 表示同种且完整几何键相等，局部编号只定位几何。
    /// 入口先观察取消，短区写前失败，精确比较错误原样返回。
    /// @complexity 访问 O(1+K) 个成员槽和边，K 为访问的边键对数；
    /// 时间 O(1+K L³)，暂存 O(L) 位，L 为双方批次边键最大有理分量位长。
    /// @thread_safety 无共享写入或分配。暂存由调用方独占，返回后可以重借。
    pub fn compare(
        &self,
        other: &RegionBoundaryComponentKey<'_, '_>,
        workspace: &mut [u32],
        cancel: CancellationToken<'_>,
    ) -> Result<Option<Ordering>> {
        let layout = self.comparison_workspace_layout(other, cancel)?;
        if self.kind != other.kind {
            return Ok(None);
        }
        let workspace = workspace.get_mut(..layout.capacity()).ok_or_else(capacity_error)?;
        for (&left, &right) in self.members.iter().zip(other.members) {
            observe(cancel)?;
            let left = index(left)?;
            let right = index(right)?;
            let order = if self.kind == RegionComponentKind::Interior {
                compare_walks(self.starts, left, other.starts, right, workspace, cancel)?
            } else {
                compare_edges(self.starts, left, other.starts, right, workspace, cancel)?
            };
            if order != Ordering::Equal {
                return Ok(Some(order));
            }
        }
        observe(cancel)?;
        Ok(Some(self.members.len().cmp(&other.members.len())))
    }
}

fn compare_walks(
    left: &WalkStarts<'_>,
    left_walk: usize,
    right: &WalkStarts<'_>,
    right_walk: usize,
    workspace: &mut [u32],
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let left_len = left.source_partition().walk(left_walk)
        .ok_or_else(invariant_error)?.edges.len();
    let right_len = right.source_partition().walk(right_walk)
        .ok_or_else(invariant_error)?.edges.len();
    for position in 0..left_len.min(right_len) {
        let left_edge = left.edge_index(left_walk, position).ok_or_else(invariant_error)?;
        let right_edge = right.edge_index(right_walk, position).ok_or_else(invariant_error)?;
        let order = compare_edges(left, left_edge, right, right_edge, workspace, cancel)?;
        if order != Ordering::Equal {
            return Ok(order);
        }
    }
    Ok(left_len.cmp(&right_len))
}

fn compare_edges(
    left: &WalkStarts<'_>,
    left_edge: usize,
    right: &WalkStarts<'_>,
    right_edge: usize,
    workspace: &mut [u32],
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let left = left.source_partition().edge_key(left_edge).ok_or_else(invariant_error)?;
    let right = right.source_partition().edge_key(right_edge).ok_or_else(invariant_error)?;
    left.compare(&right, workspace, cancel)
}
