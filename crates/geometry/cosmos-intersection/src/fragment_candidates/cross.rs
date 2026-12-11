use super::{
    FragmentCandidateCapacity, FragmentCandidateWorkspace,
    bounds::{Geometry, collect_fragment_bounds},
    sweep::rank_endpoints,
    tree::{clear, set, visit_overlapping},
};
use crate::{EventCandidatePair, PrimitiveFragment, QualifiedFragment, overlap_preflight::{invalid, observe}};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use core::ops::ControlFlow;

/// @brief 访问两组闭片段之间紧闭包围盒相交的候选对。
/// @param fragments 两组片段接续存放，分界为 `first_count`，成员之间无邻接前件。
/// @param work 初始化独占槽，树需 `capacity.cross_tree_slots()` 个，其余沿用同批扫描布局。
/// @param visit 每对以 `[第一组索引, 第二组索引]` 访问，索引均相对 `fragments`；可提前结束。
/// @pre `capacity` 的片段数与输入长度相同，H/E 覆盖分量实际位长；输入使用同一坐标合同。
/// @post 各片段先通过真实载体与端点资格核验。完成扫描时每个异组闭盒交对恰好访问一次，
/// 点、边、角与零宽/高保留。访问要求结束时返回 `Break`，取消和失败保留原错误。
/// @complexity N 为片段数，K 为实际访问的异组候选数，L 为最大分量位长。最坏时间
/// O(N log(N+1) L³ + K log(N+1)) 加访问函数本身，暂存 O(N) 槽与 O(L) 位幅值。
/// @thread_safety 同一组槽在调用期间独占，无分配或共享写状态。
pub fn visit_cross_fragment_candidates(
    fragments: &[PrimitiveFragment<'_, '_, '_>],
    first_count: usize,
    work: FragmentCandidateWorkspace<'_>,
    capacity: &FragmentCandidateCapacity,
    cancel: CancellationToken<'_>,
    mut visit: impl FnMut(EventCandidatePair) -> Result<ControlFlow<()>>,
) -> Result<ControlFlow<()>> {
    visit_cross_qualified_candidates(fragments, first_count, work, capacity, cancel, |pair, _| visit(pair))
}

/// 异组访问器先完整核对平坦原片，再携带相应的两份片段资格；不要求同组相邻连接。
/// 被访问的编号与片段始终从同一原切片读取，精确闭盒、取消及失败合同同旧入口。
pub fn visit_cross_qualified_candidates<'a, 'n, 'd>(
    fragments: &[PrimitiveFragment<'a, 'n, 'd>], first_count: usize,
    work: FragmentCandidateWorkspace<'_>, capacity: &FragmentCandidateCapacity,
    cancel: CancellationToken<'_>,
    mut visit: impl FnMut(EventCandidatePair, [QualifiedFragment<'a, 'n, 'd>; 2]) -> Result<ControlFlow<()>>,
) -> Result<ControlFlow<()>> {
    observe(cancel)?;
    if fragments.len() != capacity.bounds_slots() || first_count > fragments.len() {
        return Err(invalid());
    }
    let FragmentCandidateWorkspace { bounds, events, tree, workspace } =
        work.prefix(capacity, capacity.cross_tree_slots()?)?;
    let mut geometry = Geometry { workspace, capacity: &capacity.comparison, cancel };
    let original = collect_fragment_bounds(fragments, bounds, &mut geometry, [capacity.h, capacity.e])?;
    if first_count == 0 || first_count == fragments.len() {
        observe(cancel)?;
        return Ok(ControlFlow::Continue(()));
    }
    let (y, x) = rank_endpoints(bounds, events, &mut geometry, |slot, source, axis, side| {
        slot.fragment_coordinate(fragments[source], axis, side)
    })?;
    let (first, second) = tree.split_at_mut(capacity.tree_slots());
    let result = visit_ranked_cross_closed_boxes(first_count, [y, x], |source| bounds[source].y_rank,
        [first, second], cancel, |pair @ [a, b]| {
        visit(pair, [original.fragment(a).ok_or_else(invalid)?, original.fragment(b).ok_or_else(invalid)?])
    })?;
    observe(cancel)?;
    Ok(result)
}

/// @brief 从两轴闭端秩访问异组闭盒交对，可由调用者提前结束。
/// @pre X、Y 为同一来源域的端点排列。端点 2i 与 2i+1 对应低端与高端，
/// 同值低端先于高端。Y 秩从一开始。每棵树的叶数至少为端点数。
/// @post 每棵活动树只登记本组。每个低端只查对组，在较晚 X 低端发出一次，
/// 输出为第一组和第二组的稠密来源索引，组内按对侧 Y 低端秩访问。
/// @complexity N 个来源、B 个异组盒对，时间 O((N+B) log(N+1))，不分配。
/// @thread_safety 两棵树由调用独占，访问过程可取消。
pub fn visit_ranked_cross_closed_boxes(
    first_count: usize,
    [y, x]: [&[usize]; 2],
    y_range: impl Fn(usize) -> [usize; 2],
    mut trees: [&mut [usize]; 2],
    cancel: CancellationToken<'_>,
    mut visit: impl FnMut(EventCandidatePair) -> Result<ControlFlow<()>>,
) -> Result<ControlFlow<()>> {
    let mismatch = || Error::new(ErrorCode::ContractMismatch);
    observe(cancel)?;
    if x.len() != y.len() || x.len() % 2 != 0 || first_count > x.len() / 2 {
        return Err(mismatch());
    }
    if first_count == 0 || first_count == x.len() / 2 {
        return Ok(ControlFlow::Continue(()));
    }
    for tree in &trees {
        if !tree.len().is_power_of_two() || tree.len() / 2 < x.len() { return Err(mismatch()); }
    }
    for tree in trees.iter_mut() {
        clear(tree, cancel)?;
    }
    for &event in x {
        observe(cancel)?;
        if event >= x.len() { return Err(mismatch()); }
        let source = event / 2;
        let own = usize::from(source >= first_count);
        let [lower, upper] = y_range(source);
        if lower == 0 || upper <= lower || upper > y.len() { return Err(mismatch()); }
        if event % 2 != 0 {
            set(trees[own], lower, 0);
            continue;
        }
        let step = visit_overlapping(trees[1 - own], [lower, upper], cancel, |leaf| {
            let endpoint = *y.get(leaf).ok_or_else(mismatch)?;
            if endpoint >= y.len() || endpoint % 2 != 0 { return Err(mismatch()); }
            let other = endpoint / 2;
            if (other >= first_count) == (own == 1) { return Err(mismatch()); }
            visit([source.min(other), source.max(other)])
        })?;
        if step.is_break() {
            return Ok(step);
        }
        set(trees[own], lower, upper);
    }
    Ok(ControlFlow::Continue(()))
}
