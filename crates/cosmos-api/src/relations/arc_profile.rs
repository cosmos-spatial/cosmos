use crate::{CancellationToken, ClearanceObstacle, ClearanceSupport, ClearanceTarget, DirectedFragment, Result};
use core::mem::size_of;
pub use cosmos_region_boundary_checker::{
    CircularNearestPositions, CircularNearestSources, CircularSource, CircleTraversal, CircleClearanceMap, CircleFeasibleParameters,
    ArcClearanceEvent, ArcClearanceMap, ArcFeasibleInterval, ArcFeasibleParameters,
    ArcClearanceKnot, ArcClearanceParameter, ArcClearanceProfile, ArcParameterParts,
};

/// 按源弧方向给出点到闭直段或解析圆弧的距离与阈值的完整比较。
pub fn arc_clearance_profile(
    source: DirectedFragment, target: DirectedFragment, threshold_nm: u32,
) -> Result<ArcClearanceProfile> {
    arc_clearance_profile_with_cancel(source, target, threshold_nm, CancellationToken::empty())
}

/// @brief 给出整条解析源弧上的三态净距分段，保留孤立等号和等号区间。
/// @pre 源须为弧。每个片段起终点相异，弧两端到圆心等距。整纳米输入的端点与
/// 圆心各轴在 ±1 m 内。方向决定长短弧，实际行程可以超出输入窗。
/// @post 从源起点起每 90° 开始下一图，末图可不足 90°。图内 t 为正向半角正切。
/// 结果自持。输入、数值、资源、检查失败或取消时不交付部分分段。
/// @complexity 至多四图，每图至多 14 次出现。固定上界，调用内独占暂存，可并发只读。
pub fn arc_clearance_profile_with_cancel(
    source: DirectedFragment, target: DirectedFragment, threshold_nm: u32,
    cancel: CancellationToken<'_>,
) -> Result<ArcClearanceProfile> {
    let control = size_of::<(
        [DirectedFragment; 6], [u32; 3], [CancellationToken<'_>; 3], [Result<ArcClearanceProfile>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_arc_clearance_profile(
        source, target, threshold_nm, cancel, control,
    )
}

/// 对一条有向弧和按位置编号的多个目标，返回精确行程上的稀疏三态变动。
pub fn arc_clearance_map(
    source: DirectedFragment, targets: &[ClearanceTarget],
) -> Result<ArcClearanceMap> {
    arc_clearance_map_with_cancel(source, targets, CancellationToken::empty())
}

/// @brief 按图号和真实图内参数合并整条弧上的净距事件。接缝只保留一个位置。
/// @pre 源和各目标须满足单对输入合同。每个目标独立指定阈值，重复几何逐位置参与。
/// @post 首末组列出全部原序号，内组只列有变化者。空批仍保留源弧实际两端。
/// 结果自持。失败和取消均不交付部分组，输入错保留可判定的原目标序号。
/// @complexity N 个目标，J≤51N 次内部出现。O(N+J log(J+1)) 时间，O(N+J) 存储。
/// @thread_safety 同步只读借用输入，单调用独占暂存，提交前再次检查取消。
pub fn arc_clearance_map_with_cancel(
    source: DirectedFragment, targets: &[ClearanceTarget], cancel: CancellationToken<'_>,
) -> Result<ArcClearanceMap> {
    let outer = size_of::<(
        [DirectedFragment; 3], [&[ClearanceTarget]; 3],
        [CancellationToken<'_>; 3], [Result<ArcClearanceMap>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_arc_clearance_map(source, targets, cancel, outer)
}

/// 沿有向解析弧同时查询点、闭片段和整圆圆周。每个输入位置有独立目标编号。
pub fn arc_obstacle_map(
    source: DirectedFragment, targets: &[ClearanceObstacle],
) -> Result<ArcClearanceMap> {
    arc_obstacle_map_with_cancel(source, targets, CancellationToken::empty())
}

/// @brief 以原位置绑定每个目标的阈值，按图号及图内实值给出三态变化。
/// @pre 源为有效有向弧，实际路径可出窗。目标使用同一 P0 坐标系，整圆的圆心与圆上点相异。
/// @post 圆周只有一个目标身份，无填充含义。空批仍有两端。失败或取消不交付部分结果。
/// @complexity N 个目标，J≤51N 次内部出现。O(N+J log(J+1)) 时间，O(N+J) 存储。
/// @thread_safety 同步借用原切片，调用内独占暂存，结果自持，提交前复查取消。
pub fn arc_obstacle_map_with_cancel(
    source: DirectedFragment, targets: &[ClearanceObstacle], cancel: CancellationToken<'_>,
) -> Result<ArcClearanceMap> {
    let outer = size_of::<(
        [DirectedFragment; 3], [&[ClearanceObstacle]; 3], [CancellationToken<'_>; 3], [Result<ArcClearanceMap>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_arc_obstacle_map(source, targets, cancel, outer)
}

/// 从指定起点沿指定方向走一整周，比较到各目标的距离与阈值。
pub fn circle_obstacle_map(
    source: CircleTraversal, targets: &[ClearanceObstacle],
) -> Result<CircleClearanceMap> {
    circle_obstacle_map_with_cancel(source, targets, CancellationToken::empty())
}

/// @brief 一周按弧向分成四张图，图内 t 为从图首转过角度的半角正切。
/// @pre 源圆心与起点为同一坐标系下的相异 P0 点。目标为点、闭片段或整圆圆周。
/// @post 出发与返回是同位的两个行程端，各列出全部来源。三个内部接缝各只出现一次，
/// 无变化时省去。可行区间不跨首尾合并。空批仍保留两端，错误或取消不交付部分结果。
/// @complexity N 个目标，J≤51N 次内部出现。O(N+J log(J+1)) 时间，O(N+J) 存储。
/// @thread_safety 原切片仅同步借用，独占受控暂存，提交前复查取消。
pub fn circle_obstacle_map_with_cancel(
    source: CircleTraversal, targets: &[ClearanceObstacle], cancel: CancellationToken<'_>,
) -> Result<CircleClearanceMap> {
    let outer = size_of::<(
        [CircleTraversal; 3], [&[ClearanceObstacle]; 3], [CancellationToken<'_>; 3],
        [Result<CircleClearanceMap>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_circle_obstacle_map(source, targets, cancel, outer)
}

/// 返回有向解析圆弧上到单个闭支撑最近的全部参数闭分量。
pub fn arc_nearest_positions(
    source: DirectedFragment, target: ClearanceSupport,
) -> Result<CircularNearestPositions> {
    arc_nearest_positions_with_cancel(source,target,CancellationToken::empty())
}

/// @brief 按原方向在真实弧域上求最小，图内参数仍为半角正切。
/// @pre 源须为非退化普通圆弧。目标沿用单个闭支撑合同。
/// @post 保留孤立位置与同心连续分量。用 at(t) 解码全部足点。错误或取消不交付。
/// @complexity 至多四图和六个正距位置，独占有界字区。结果按值保存，可并发只读。
pub fn arc_nearest_positions_with_cancel(
    source: DirectedFragment, target: ClearanceSupport, cancel: CancellationToken<'_>,
) -> Result<CircularNearestPositions> {
    nearest(CircularSource::Arc(source),target,cancel)
}

/// 返回按指定方向恰走一周时的全部最近位置。
pub fn circle_nearest_positions(
    source: CircleTraversal, target: ClearanceSupport,
) -> Result<CircularNearestPositions> {
    circle_nearest_positions_with_cancel(source,target,CancellationToken::empty())
}

/// @brief 对闭目标求一周内全部全局最近时刻。
/// @pre 源心与出发点不同，均为 P0 整纳米输入。整圆只代表圆周。
/// @post 出发和返回分别保留，不跨越接缝合并。失败或取消不交付。
/// @complexity 四图、至多六个正距位置，时间和独占存储均有常数界。
pub fn circle_nearest_positions_with_cancel(
    source: CircleTraversal, target: ClearanceSupport, cancel: CancellationToken<'_>,
) -> Result<CircularNearestPositions> {
    nearest(CircularSource::Traversal(source),target,cancel)
}

fn nearest(
    source: CircularSource, target: ClearanceSupport, cancel: CancellationToken<'_>,
) -> Result<CircularNearestPositions> {
    let outer = size_of::<(
        [CircularSource; 5], [ClearanceSupport; 5], [CancellationToken<'_>; 5],
        [Result<CircularNearestPositions>; 5],
    )>() as u64;
    cosmos_region_boundary_checker::publish_circular_nearest_positions(source,target,cancel,outer)
}

/// 列出与整条普通有向弧达到全局最短距离的全部原号。
pub fn arc_nearest_among(
    source: DirectedFragment, targets: &[ClearanceSupport],
) -> Result<Option<CircularNearestSources<'_>>> {
    arc_nearest_among_with_cancel(source,targets,CancellationToken::empty())
}

/// @brief 在原始角域和目标编号上共同取最小值。空切片仍须校验源。
/// @pre 与单对普通弧查询同域，目标数适合 u32。结果借用本次切片。
/// @post 所有重复和并列来源按原号升序，空批无值。取消和错误不交付。
/// @complexity 校验 N 项后，排名与核验各扫描 N 项，另复制 K 个原号。暂存 N 个 u32 和单份独占数值区。
pub fn arc_nearest_among_with_cancel<'a>(
    source: DirectedFragment, targets: &'a [ClearanceSupport], cancel: CancellationToken<'_>,
) -> Result<Option<CircularNearestSources<'a>>> {
    among(CircularSource::Arc(source),targets,cancel)
}

/// 列出与整圆一周达到最短距离的所有原始目标。
pub fn circle_nearest_among(
    source: CircleTraversal, targets: &[ClearanceSupport],
) -> Result<Option<CircularNearestSources<'_>>> {
    circle_nearest_among_with_cancel(source,targets,CancellationToken::empty())
}

/// @brief 在指定行程一周和全部目标上共同取小。首尾可同属一个获胜来源的最近集。
/// @pre 起点与圆心相异。目标数适合 u32，结果存续期借用原目标切片。
/// @post 调用 positions(i) 可查询各项完整达值位置。空批无值，失败或取消不交付。
/// @complexity O(N) 时间，单次调用顺序复用独占数值区，暂存 N 个 u32，结果 K 个 u32。
pub fn circle_nearest_among_with_cancel<'a>(
    source: CircleTraversal, targets: &'a [ClearanceSupport], cancel: CancellationToken<'_>,
) -> Result<Option<CircularNearestSources<'a>>> {
    among(CircularSource::Traversal(source),targets,cancel)
}

fn among<'a>(
    source: CircularSource, targets: &'a [ClearanceSupport], cancel: CancellationToken<'_>,
) -> Result<Option<CircularNearestSources<'a>>> {
    let outer = size_of::<(
        [CircularSource; 5], [&[ClearanceSupport]; 5], [CancellationToken<'_>; 5],
        [Result<Option<CircularNearestSources<'_>>>; 5],
    )>() as u64;
    cosmos_region_boundary_checker::publish_circular_nearest_among(source,targets,cancel,outer)
}
