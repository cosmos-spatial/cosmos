use super::{
    RegionBoundaryComponentKeys, RegionBoundaryComponentKeysStorage, WalkStarts, group,
    region_boundary_component_keys_capacity,
};
use crate::storage::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};

/// @brief 按左侧游走与逐边右侧归属建立同批分量键。
/// @pre 来源为绑定已检规范分割的起点结果。解读跨批身份需采用同一坐标系、
/// 单位和规则。各缓冲按布局准备且独占。
/// @post 内部分量列出按完整游走键排序的本批游走号。孔和无界外部
/// 列出按精确几何键排序的本批规范边号。内切孔的右侧归属可以在同一游走内改变。
/// @return 取消优先，短区在首次写入前拒绝。执行中失败不封存视图，缓冲可以复用。
/// @complexity C、W、E 分别为分量、游走与边数，L 为精确边键最大有理分量位长。
/// 计数与归组耗时 O(C+W+E)，组内堆排序另有 O(W log(W+1)+E log(E+1)) 次
/// 比较和索引交换。每次几何比较的时间上界为 O(L³)。
/// 输出 C+1+W+E 槽，比较暂存 O(L) 位，额外控制空间 O(1)，无分配。
/// @thread_safety 无共享写状态。成功结果只借实际起点与封存输出，比较暂存可立即重借。
pub fn build_region_boundary_component_keys<'s, 'o>(
    starts: &'s WalkStarts<'s>,
    storage: RegionBoundaryComponentKeysStorage<'o, '_>,
    cancel: CancellationToken<'_>,
) -> Result<RegionBoundaryComponentKeys<'s, 'o>> {
    let plan = region_boundary_component_keys_capacity(starts, cancel)?;
    let output = storage.output.get_mut(..plan.output_layout().capacity())
        .ok_or_else(capacity_error)?;
    let comparison = plan.workspace_layout();
    let workspace = storage.workspace.get_mut(..comparison.capacity())
        .ok_or_else(capacity_error)?;
    let (directory, members) = output.split_at_mut(plan.directory_slots);
    group::collect(starts.source_partition(), directory, members, cancel)?;
    group::sort(starts, directory, members, workspace, cancel)?;
    observe(cancel)?;
    Ok(RegionBoundaryComponentKeys::seal(starts, directory, members, comparison))
}
