use super::{RegionBoundaryComponentKey, WalkStarts};
use crate::storage::index;
use cosmos_memory::BufferLayout;

/// 绑定实际游走起点与封存分组索引的借用视图。同批分量号只用于查找键。
pub struct RegionBoundaryComponentKeys<'s, 'o> {
    starts: &'s WalkStarts<'s>,
    directory: &'o [u64],
    members: &'o [u64],
    comparison: BufferLayout<u32>,
}

impl<'s, 'o> RegionBoundaryComponentKeys<'s, 'o> {
    pub(super) fn seal(
        starts: &'s WalkStarts<'s>,
        directory: &'o [u64],
        members: &'o [u64],
        comparison: BufferLayout<u32>,
    ) -> Self {
        Self { starts, directory, members, comparison }
    }

    pub fn source_walk_starts(&self) -> &'s WalkStarts<'s> {
        self.starts
    }

    pub fn component_count(&self) -> usize {
        self.directory.len() - 1
    }

    /// 用原计算边界的分量号借出键，O(1)。越界返回 `None`。
    /// 无界外部沿用来源的外部号，空区域也有该键。
    pub fn component(&self, component: usize) -> Option<RegionBoundaryComponentKey<'s, 'o>> {
        let kind = self.starts.source_partition().source_boundary().component_kind(component)?;
        let start = index(*self.directory.get(component)?).ok()?;
        let end = index(*self.directory.get(component.checked_add(1)?)?).ok()?;
        let members = self.members.get(start..end)?;
        Some(RegionBoundaryComponentKey::seal(self.starts, kind, members, self.comparison))
    }
}
