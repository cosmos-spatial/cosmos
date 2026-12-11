use crate::{
    PublishedRegion, PublishedRegionComponent, PublishedRegionEdge, PublishedRegionWalk,
    error::{capacity_error, observe, rejected, require}, publication::separate::bounds::Bounds,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::RegionComponentKind::{Exterior, Hole, Interior};
use core::mem::size_of;

// 发布目录按外部、内部、孔顺序编号。单一内部分量必为 1。
pub(super) const MATERIAL: usize = 1;

/// @brief 预筛一个有孔材料。已发布边界的每个顶点至少有一条出边，P == E
/// 因此排除游走重复经过同一点、孔壳共点和孔孔共点。
/// @complexity O(1) 时间和空间，只读冻结目录，无分配。
pub(super) fn admits(source: &PublishedRegion) -> Result<bool> {
    let material = source.component(MATERIAL).ok_or_else(rejected)?;
    Ok(source.point_count() == source.edge_count() && source.component_count() > 2
        && material.kind == Interior && material.member_count() == source.walk_count())
}

/// @brief 规划一个完整外壳或孔环。外壳始终保留，孔仅在闭整数外包严格分离时省去。
/// @pre 输入为单一内部分量的已发布候选，窗口盒覆盖窗口的整个闭材料。
/// @return 同一游走右侧跨分量、成员不全或无法求保守盒时返回 None，保留通用路线。
/// @complexity O(L) 定宽操作和 O(1) 空间，L 是游走边数。圆弧闭盒包括整个支撑圆。
/// @thread_safety 只借已发布目录，按边观察当前调用的取消。
pub(super) fn plan_ring(
    source: &PublishedRegion, id: usize, walk: &PublishedRegionWalk<'_>, window: Bounds,
    cancel: CancellationToken<'_>,
) -> Result<Option<bool>> {
    let inner = source.component(MATERIAL).ok_or_else(rejected)?;
    if walk.left_component != MATERIAL || inner.member(id) != Some(id) { return Ok(None); }
    let first = walk.edge(0).ok_or_else(rejected)?;
    let right = source.edge(first).ok_or_else(rejected)?.right_component;
    let group = source.component(right).ok_or_else(rejected)?;
    let shell = right == 0;
    if group.kind != (if shell { Exterior } else { Hole }) || group.member_count() != walk.edge_count() {
        return Ok(None);
    }
    let anchor = source.edge(group.member(0).ok_or_else(rejected)?).ok_or_else(rejected)?;
    if anchor.walk != id { return Ok(None); }

    let mut bounds: Option<Bounds> = None;
    for edge in walk.edges() {
        observe(cancel)?;
        let edge = source.edge(edge).ok_or_else(rejected)?;
        if edge.walk != id || edge.left_component != MATERIAL || edge.right_component != right {
            return Ok(None);
        }
        if !shell {
            let Some(next) = Bounds::for_edge(source, &edge)? else { return Ok(None); };
            if let Some(bounds) = &mut bounds { bounds.include(next); } else { bounds = Some(next); }
        }
    }
    Ok(Some(shell || !bounds.ok_or_else(rejected)?.separate(window)))
}

/// @brief 按实际分量成员核对单一外壳及孔环资格，返回外部唯一右邻游走。
/// @pre `source` 是实际参与交集的已发布持有者，原编号和边后继来自已检分割。
/// @post 每个补集分量的右邻边都是某条完整游走的互异成员。每个游走都属于同一材料，
/// 没有重复顶点。由于右邻组互异且完整覆盖 E 条边，外壳和各孔一一对应。
/// @complexity O(E+W+C) 时间和 O(1) 空间，E、W、C 分别为边、游走和分量数。
/// @thread_safety 只读原冻结目录，按分量与成员观察取消。
pub(super) fn checked_shell(source: &PublishedRegion, cancel: CancellationToken<'_>) -> Result<usize> {
    require(source.point_count() == source.edge_count() && source.component_count() > 2
        && source.component_count().checked_sub(1) == Some(source.walk_count()))?;
    let inner = source.component(MATERIAL).ok_or_else(rejected)?;
    require(inner.kind == Interior && inner.member_count() == source.walk_count())?;
    for (id, member) in inner.members().enumerate() {
        observe(cancel)?;
        require(id == member && source.walk(id).ok_or_else(rejected)?.left_component == MATERIAL)?;
    }

    let mut shell = None;
    let mut covered = 0usize;
    for right in (0..source.component_count()).filter(|&right| right != MATERIAL) {
        observe(cancel)?;
        let group = source.component(right).ok_or_else(rejected)?;
        require(group.kind == (if right == 0 { Exterior } else { Hole }))?;
        let first = source.edge(group.member(0).ok_or_else(rejected)?).ok_or_else(rejected)?;
        let walk = source.walk(first.walk).ok_or_else(rejected)?;
        require(walk.left_component == MATERIAL && walk.edge_count() == group.member_count())?;
        if right == 0 { shell = Some(first.walk); }

        // 右侧成员按稳定边键排序，边号也按同一键排序。逐项归属加严格递增
        // 证明成员无重无漏，无需全板位图。总覆盖另由调用方按真实闭游走核对。
        let mut previous = None;
        for id in group.members() {
            observe(cancel)?;
            let edge = source.edge(id).ok_or_else(rejected)?;
            require(previous.is_none_or(|old| old < id) && edge.walk == first.walk
                && edge.left_component == MATERIAL && edge.right_component == right)?;
            previous = Some(id);
        }
        covered = covered.checked_add(group.member_count()).ok_or_else(capacity_error)?;
    }
    require(covered == source.edge_count())?;
    shell.ok_or_else(rejected)
}

/// 资格及独立分量遍历的同时存活控制，闭盒数值控制沿用选择模块的既有计量。
pub(super) fn control_bytes() -> usize {
    size_of::<(
        [PublishedRegionComponent<'_>; 6], [PublishedRegionWalk<'_>; 3], [PublishedRegionEdge<'_>; 5],
        [Bounds; 4], [Option<Bounds>; 3], [CancellationToken<'_>; 5], [Option<usize>; 4],
        [Result<Option<bool>>; 2], [Result<usize>; 2], [usize; 22],
    )>()
}
