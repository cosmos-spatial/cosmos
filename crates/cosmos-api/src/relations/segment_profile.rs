use crate::{CancellationToken, DirectedFragment, Point, Result};
use core::mem::size_of;
pub use cosmos_region_boundary_checker::{
    SegmentNearestPositions, SegmentNearestSources,
    ClearanceCondition, ClearanceRule, ArcFeasibleNearest, CircleFeasibleNearest, FeasibleNearest, FeasibleSteps, FeasibleWindow, NearestSteps, FeasibleInterval, FeasibleParameters,
    ClearanceFeet, ClearanceFoot, ClearanceFootKind, NearestSupports,
    RoundClearanceHits, RoundClearanceTarget,
    NearestRoundSupports, RoundSupport,
    ClearanceLocation, ClearancePoint, ClearanceStates,
    ClearanceChange, ClearanceCounts, ClearanceEvent, ClearanceMap, ClearanceMapCost, ClearanceTarget,
    ClearanceObstacle, ClearanceSupport,
    ClearanceKnot, ClearanceParameter, ClearanceParameterParts, ClearanceProfile,
};

/// 返回沿整条源段到闭直段或解析圆弧的距离与阈值的比较，保留孤立等号和等号区间。
pub fn segment_clearance_profile(
    source: [Point; 2], target: DirectedFragment, threshold_nm: u32,
) -> Result<ClearanceProfile> {
    segment_clearance_profile_with_cancel(source, target, threshold_nm, CancellationToken::empty())
}

/// @brief 用 P(t)=(1−t)A+tB，0≤t≤1，按 t 严格升序给出点和开区间的三态比较。
/// @pre 同一坐标系，源和目标端点、圆心均为每轴 ±1 m 内的整纳米输入。目标两端
/// 相异，弧心到两端等距。A=B 时仍保留完整的常值参数域。阈值为非负整纳米。
/// @post 结果绑定原输入并自持。每个切点和其后开区间各自比较真实距离与阈值，
/// 末点无后继。比较不做网格舍入。输入、容量、资源、取消或检查失败时不交付结果。
/// @complexity 单对至多 12 次事件出现，时间和存储均为 O(1)。
/// @thread_safety 每次调用独占工作区。只读输入可共享，取消在提交前再次检查。
pub fn segment_clearance_profile_with_cancel(
    source: [Point; 2], target: DirectedFragment, threshold_nm: u32, cancel: CancellationToken<'_>,
) -> Result<ClearanceProfile> {
    let control = size_of::<(
        [[Point; 2]; 3], [DirectedFragment; 3], [u32; 3],
        [CancellationToken<'_>; 3], [Result<ClearanceProfile>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_segment_clearance_profile(
        source, target, threshold_nm, cancel, control,
    )
}

/// 按参数分组给出每个目标相对自身阈值的比较变化，保持原位置和重复来源。
pub fn segment_clearance_map(
    source: [Point; 2], targets: &[ClearanceTarget],
) -> Result<ClearanceMap> {
    segment_clearance_map_with_cancel(source, targets, CancellationToken::empty())
}

/// @brief 在同一源参数 `t∈[0,1]` 合并多个闭目标的全部净距三态分段。
/// @pre 与单对查询相同的 P0 坐标和目标片段约束。每个目标自带整纳米阈值。
/// @post 首末组列出全部目标。内部组仅列自身比较发生变化的目标，按原序号升序。
/// 点和开区间的计数覆盖全体目标。空批有两个空组，无最小裕量。结果自持，
/// 目标序号只在本次输入次序下有意义。输入、容量、预算、核验失败或取消均不交付。
/// @complexity N 个目标，J≤10N 次内部出现。O(N+J log(J+1)) 时间，O(N+J) 存储。
/// @thread_safety 输入仅在同步调用内借用，私有工作区顺序复用，无共享写入。
pub fn segment_clearance_map_with_cancel(
    source: [Point; 2], targets: &[ClearanceTarget], cancel: CancellationToken<'_>,
) -> Result<ClearanceMap> {
    let outer = size_of::<(
        [[Point; 2]; 3], [&[ClearanceTarget]; 3], [CancellationToken<'_>; 3], [Result<ClearanceMap>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_segment_clearance_map(source, targets, cancel, outer)
}

/// 沿有向直段同时查询点、闭片段和整圆圆周。每个输入位置有独立目标编号。
pub fn segment_obstacle_map(
    source: [Point; 2], targets: &[ClearanceObstacle],
) -> Result<ClearanceMap> {
    segment_obstacle_map_with_cancel(source, targets, CancellationToken::empty())
}

/// @brief 以原位置绑定每个目标的阈值，按源参数实值给出三态变化。
/// @pre 源可静止，保留完整参数域。目标使用同一 P0 坐标系，整圆的圆心与圆上点相异。
/// @post 圆周只有一个目标身份，无填充含义。空批仍有两端。失败或取消不交付部分结果。
/// @complexity N 个目标，J≤10N 次内部出现。O(N+J log(J+1)) 时间，O(N+J) 存储。
/// @thread_safety 同步借用原切片，调用内独占暂存，结果自持，提交前复查取消。
pub fn segment_obstacle_map_with_cancel(
    source: [Point; 2], targets: &[ClearanceObstacle], cancel: CancellationToken<'_>,
) -> Result<ClearanceMap> {
    let outer = size_of::<(
        [[Point; 2]; 3], [&[ClearanceObstacle]; 3], [CancellationToken<'_>; 3], [Result<ClearanceMap>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_segment_obstacle_map(source, targets, cancel, outer)
}

/// 返回整条直段上到给定闭支撑距离最小的全部参数闭分量。
pub fn segment_nearest_positions(
    source: [Point; 2], target: ClearanceSupport,
) -> Result<SegmentNearestPositions> {
    segment_nearest_positions_with_cancel(source,target,CancellationToken::empty())
}

/// @brief 以真实距离求 `P(t)=(1−t)A+tB` 在 `[0,1]` 上的全部最近位置。
/// @pre 同一 P0 坐标系。目标是点、非退化闭直段、有向圆弧或整圆圆周。
/// @post 返回最大闭区间及孤立时刻，静止源保留全程。对结果调用 at(t) 可取对应
/// 全部足点，包括双端并列和圆心整族。输入、资源、检查失败和取消均不交付。
/// @complexity 单对常数次精确比较，至多五个候选分量，值自持，工作区仅在本次调用内独占。
pub fn segment_nearest_positions_with_cancel(
    source: [Point; 2], target: ClearanceSupport, cancel: CancellationToken<'_>,
) -> Result<SegmentNearestPositions> {
    let outer = size_of::<(
        [[Point; 2]; 3], [ClearanceSupport; 3], [CancellationToken<'_>; 3], [Result<SegmentNearestPositions>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_segment_nearest_positions(source,target,cancel,outer)
}

/// 返回与整条源段达到全局最短距离的所有原始目标。空切片返回 None。
pub fn segment_nearest_among(
    source: [Point; 2], targets: &[ClearanceSupport],
) -> Result<Option<SegmentNearestSources<'_>>> {
    segment_nearest_among_with_cancel(source,targets,CancellationToken::empty())
}

/// @brief 同时对行程参数和目标取最小值，按输入次序返回全部获胜来源。
/// @pre 目标数适合 u32。源可静止，坐标系与单对查询相同。结果借用原目标切片。
/// @post 重复和反向出现各自保留，按结果序号调用 positions 可取各自完整最近集。
/// 非法目标报原号，取消或失败不交付。此查询不按工艺阈值筛选。
/// @complexity N 个目标、K 个获胜来源，O(N) 时间，N 个 u32 暂存和 K 个 u32 载荷。
/// 数值工作区在调用中独占并顺序复用，提交前再次观察取消。
pub fn segment_nearest_among_with_cancel<'a>(
    source: [Point; 2], targets: &'a [ClearanceSupport], cancel: CancellationToken<'_>,
) -> Result<Option<SegmentNearestSources<'a>>> {
    let outer = size_of::<(
        [[Point; 2]; 3], [&[ClearanceSupport]; 3], [CancellationToken<'_>; 3],
        [Result<Option<SegmentNearestSources<'_>>>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_segment_nearest_among(source,targets,cancel,outer)
}
