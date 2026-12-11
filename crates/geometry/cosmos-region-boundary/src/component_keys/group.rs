use super::WalkStarts;
use crate::{
    CanonicalRegionBoundary,
    RegionComponentKind::Interior,
    storage::{capacity_error, index, invariant_error, observe, slot},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::try_sort;

/// 分量目录先计数，再作前缀和并原地充当写游标。成员仅从已检分割
/// 读取，所有游走和所有右邻边各写一次，分组时间 O(C+W+E)。
pub(super) fn collect(
    part: &CanonicalRegionBoundary<'_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_>,
    directory: &mut [u64],
    members: &mut [u64],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let (end, cursors) = directory.split_last_mut().ok_or_else(invariant_error)?;
    for cursor in cursors.iter_mut() {
        observe(cancel)?;
        *cursor = 0;
    }
    visit(part, cancel, |component, _| {
        let count = cursors.get_mut(component).ok_or_else(invariant_error)?;
        *count = count.checked_add(1).ok_or_else(capacity_error)?;
        Ok(())
    })?;
    let mut total = 0u64;
    for cursor in cursors.iter_mut() {
        observe(cancel)?;
        let count = *cursor;
        *cursor = total;
        total = total.checked_add(count).ok_or_else(capacity_error)?;
    }
    if index(total)? != members.len() {
        return Err(invariant_error());
    }
    visit(part, cancel, |component, member| {
        let cursor = cursors.get_mut(component).ok_or_else(invariant_error)?;
        *members.get_mut(index(*cursor)?).ok_or_else(invariant_error)? = slot(member)?;
        *cursor = cursor.checked_add(1).ok_or_else(capacity_error)?;
        Ok(())
    })?;
    // 游标已推进至每组末尾。恢复目录时从左向右保留上一游标，
    // 使空组也对应一个有效的空区间。
    let mut start = 0;
    for cursor in cursors {
        observe(cancel)?;
        core::mem::swap(cursor, &mut start);
    }
    *end = start;
    Ok(())
}

fn visit(
    part: &CanonicalRegionBoundary<'_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
    mut member: impl FnMut(usize, usize) -> Result<()>,
) -> Result<()> {
    for walk in 0..part.walk_count() {
        observe(cancel)?;
        let side = part.walk(walk).ok_or_else(invariant_error)?.left_component;
        member(side, walk)?;
    }
    for edge in 0..part.edge_count() {
        observe(cancel)?;
        let side = part.edge(edge).ok_or_else(invariant_error)?.right_component;
        member(side, edge)?;
    }
    Ok(())
}

/// 同批不同游走拥有互异的首边键，先比较首边即可决定组内顺序。
/// 补集的各成员本身就是规范边。这里只重排组内索引，目录仍按源分量号解释。
pub(super) fn sort(
    starts: &WalkStarts<'_>,
    directory: &[u64],
    members: &mut [u64],
    workspace: &mut [u32],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let part = starts.source_partition();
    let source = part.source_boundary();
    for (component, bounds) in directory.windows(2).enumerate() {
        observe(cancel)?;
        let range = index(bounds[0])?..index(bounds[1])?;
        let group = members.get_mut(range).ok_or_else(invariant_error)?;
        let kind = source.component_kind(component).ok_or_else(invariant_error)?;
        let edge = |member| {
            let member = index(member)?;
            let edge = if kind == Interior {
                starts.edge_index(member, 0).ok_or_else(invariant_error)?
            } else {
                member
            };
            part.edge_key(edge).ok_or_else(invariant_error)
        };
        try_sort(group, |&left, &right| edge(left)?.compare(&edge(right)?, workspace, cancel))?;
    }
    Ok(())
}
