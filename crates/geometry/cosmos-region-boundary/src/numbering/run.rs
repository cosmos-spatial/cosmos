use super::{
    RegionBoundaryNumbering, RegionBoundaryNumberingStorage, map::NumberingMap,
    region_boundary_numbering_capacity,
};
use crate::{
    RegionBoundaryComponentKeys, RegionComponentKind,
    storage::{capacity_error, invariant_error, observe, slot},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::SupportPredicates;

/// @brief 按规范 01 §4.8 组织已检分割并回填稳定引用。
/// @pre `keys` 绑定完整规范分割与游走起点，精确点及有向边的键在同层互异。
/// 同一坐标系和单位下使用真实坐标排序。调用方按同批布局准备独占缓冲。
/// @post 四层置换双向互逆。点和有向边按精确几何键排序，游走按循环最小序列排序。
/// 分量依本视图布局按外部、内部、孔排列，同类按键排序。端点和左右分量
/// 逐边由源记录映射，游走的旋转保留原闭合后继及内切处的归属变化。
/// @return 先观察取消，任一短缓冲写前拒绝。执行错误或取消时不封存视图，缓冲可复用。
/// @complexity P、E、W、C 分别为点、边、游走、分量数，L 为点和边键的最大有理
/// 分量位长。计数、求逆、建立逐边游走归属耗时 O(P+E+W+C)。排序另需
/// O((P log(P+1)+E log(E+1)) L³ + W log(W+1)+C log(C+1)) 时间。
/// 使用 O(P+E+W+C) 个输出索引及 O(L) 位比较暂存，额外控制空间 O(1)，无分配。
/// @thread_safety 无共享写状态。成功值借实际分量键和封存输出，比较暂存可立即重借。
pub fn build_region_boundary_numbering<'s, 'o>(
    keys: &'s RegionBoundaryComponentKeys<'s, 's>,
    storage: RegionBoundaryNumberingStorage<'o, '_>,
    cancel: CancellationToken<'_>,
) -> Result<RegionBoundaryNumbering<'s, 'o>> {
    let plan = region_boundary_numbering_capacity(keys, cancel)?;
    let output = storage.output.get_mut(..plan.output_layout().capacity()).ok_or_else(capacity_error)?;
    let workspace = storage.workspace.get_mut(..plan.workspace_layout().capacity()).ok_or_else(capacity_error)?;
    let [point_slots, edge_slots, walk_slots, component_slots] = plan.map_slots;
    let (points, rest) = output.split_at_mut(point_slots);
    let (edges, rest) = rest.split_at_mut(edge_slots);
    let (walks, rest) = rest.split_at_mut(walk_slots);
    let (components, edge_walks) = rest.split_at_mut(component_slots);

    let starts = keys.source_walk_starts();
    let part = starts.source_partition();
    let points = {
        let mut compare = plan.point_comparison.as_ref().map(|capacity| {
            SupportPredicates::new(workspace, capacity, cancel)
        }).transpose()?;
        NumberingMap::sort(points, |a, b| {
            let a = part.point(a).ok_or_else(invariant_error)?;
            let b = part.point(b).ok_or_else(invariant_error)?;
            compare.as_mut().ok_or_else(invariant_error)?.refined_points(&a, &b)
        }, cancel)?
    };
    let edges = NumberingMap::sort(edges, |a, b| {
        let a = part.edge_key(a).ok_or_else(invariant_error)?;
        let b = part.edge_key(b).ok_or_else(invariant_error)?;
        a.compare(&b, workspace, cancel)
    }, cancel)?;

    // 两条游走的首边互异。首边稳定号的顺序与完整游走序列的字典序等价。
    let first_edge = |walk| {
        let first = starts.edge_index(walk, 0).ok_or_else(invariant_error)?;
        edges.stable(first).ok_or_else(invariant_error)
    };
    let walks = NumberingMap::sort(walks, |a, b| Ok(first_edge(a)?.cmp(&first_edge(b)?)), cancel)?;
    let rank = |component| component_rank(keys, &walks, &edges, component);
    let components = NumberingMap::sort(components, |a, b| Ok(rank(a)?.cmp(&rank(b)?)), cancel)?;

    // 每条源规范边恰在一个连续游走区间中。一次扫描建立反向归属，
    // 回读边时可在常数时间取得所属游走和闭合后继。
    for walk in 0..part.walk_count() {
        observe(cancel)?;
        let range = part.walk(walk).ok_or_else(invariant_error)?.edges;
        let walk = slot(walk)?;
        for owner in edge_walks.get_mut(range).ok_or_else(invariant_error)? {
            observe(cancel)?;
            *owner = walk;
        }
    }
    observe(cancel)?;
    Ok(RegionBoundaryNumbering { keys, points, edges, walks, components, edge_walks })
}

fn component_rank(
    keys: &RegionBoundaryComponentKeys<'_, '_>,
    walks: &NumberingMap<'_>,
    edges: &NumberingMap<'_>,
    component: usize,
) -> Result<(u8, usize)> {
    let key = keys.component(component).ok_or_else(invariant_error)?;
    // 唯一外部允许没有成员。同种内部或孔的非空有序成员互斥，
    // 因此首成员稳定号就决定完整键的同组顺序。
    use RegionComponentKind::{Exterior, Hole, Interior};
    let first = || key.member(0).ok_or_else(invariant_error);
    match key.kind() {
        Exterior => Ok((0, 0)),
        Interior => Ok((1, walks.stable(first()?).ok_or_else(invariant_error)?)),
        Hole => Ok((2, edges.stable(first()?).ok_or_else(invariant_error)?)),
    }
}
