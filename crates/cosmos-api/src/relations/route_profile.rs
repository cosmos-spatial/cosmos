use crate::{CancellationToken, ClearanceObstacle, Point, Result, RoundClearanceTarget};
use core::mem::size_of;
pub use cosmos_region_boundary_checker::{
    RouteClearanceProfile, RouteDomain, RouteKnot, RouteParameter, RoutePiece, RoutePosition,
    RouteFeasible, RouteInterval, RouteLocation,
    RouteNearest, RouteNearestInterval, RouteVisit,
    RouteFeasibleNearest, RouteOptimalInterval,
    RouteClearanceHit, RouteClearanceHits,
    RoutePadClearanceHits, RoutePadTarget,
    RouteRoundClearanceHits,
    RouteMarginProfile, RouteStates,
};

/// 沿连续的直段、解析弧和整周序列，求相对一个闭目标的精确净距分段。
pub fn route_clearance_profile(
    pieces: &[RoutePiece], domain: RouteDomain, obstacle: ClearanceObstacle,
) -> Result<RouteClearanceProfile<'_>> {
    route_clearance_profile_with_cancel(pieces, domain, obstacle, CancellationToken::empty())
}

/// @brief 每个原接头只交付一次，保留它在前后片上的两份局部坐标。
/// @pre 1 至 u32::MAX 个相接的有向片，端点及圆心在同一 P0 整纳米坐标系内。
/// Loop 要求闭合。普通弧端点相异，整周必须用 Circle，静止片有完整参数域。
/// @post 起点排第一，Loop 末行的开区间回到起点。重复经过按原序分别给出。
/// 不作等弧长换算。断接、容量、资源、检查失败及取消均不交付部分结果。
/// @complexity N 片、J 个内部事件，时间和存储均为 O(N+J)。
/// @thread_safety 结果借用原路径，工作区在一次同步调用中独占，冻结后可并发只读。
pub fn route_clearance_profile_with_cancel<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, obstacle: ClearanceObstacle,
    cancel: CancellationToken<'_>,
) -> Result<RouteClearanceProfile<'a>> {
    let outer = size_of::<(
        [&[RoutePiece]; 3], [RouteDomain; 3], [ClearanceObstacle; 3], [CancellationToken<'_>; 3],
        [Result<RouteClearanceProfile<'_>>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_route_clearance_profile(pieces, domain, obstacle, cancel, outer)
}

/// 求整条复合路径上到指定点的全部最近经过，包含整片等距和不同原片上的并列。
pub fn route_nearest_to(
    pieces: &[RoutePiece], domain: RouteDomain, reference: Point,
) -> Result<RouteNearest<'_>> {
    route_nearest_to_with_cancel(pieces, domain, reference, CancellationToken::empty())
}

/// @brief 精确最小化到给定点的欧氏距离，按原域交付全部极大闭分量。
/// @pre 同一 P0 坐标系，片数、接续、弧向和周期声明与 route_clearance_profile 相同。
/// @post 原号从零开始。停驻和圆心等距时保留整片，接头并成一次经过。
/// 不施加额外净距限制。输入、资源、精确比较、核验失败或取消时不交付部分解。
/// @complexity N 片、R 个分量，O(N) 时间和暂存，O(R+1) 结果，不比较片对。
/// @thread_safety 原片序列只读借用，工作区由同步调用独占，提交前复查取消。
pub fn route_nearest_to_with_cancel<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, reference: Point, cancel: CancellationToken<'_>,
) -> Result<RouteNearest<'a>> {
    let outer = size_of::<(
        [&[RoutePiece]; 3], [RouteDomain; 3], [Point; 3], [CancellationToken<'_>; 3],
        [Result<RouteNearest<'_>>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_route_nearest_to(pieces, domain, reference, cancel, outer)
}

/// 列出整条路径上曾低于或等于各自阈值的目标，按原目标顺序保留重复项。
pub fn route_clearance_hits<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, targets: &'a [ClearanceObstacle],
) -> Result<RouteClearanceHits<'a>> {
    route_clearance_hits_with_cancel(pieces, domain, targets, CancellationToken::empty())
}

/// @brief 逐目标比较全行程最短距离和该目标的整纳米阈值。
/// @pre 同一 P0 坐标系，非空原路径按指定域连续，两批长度各不超过 u32::MAX。
/// @post 对每个命中给出 Less 或 Equal 和最早出现该关系的片号。先等于再严格小于时，
/// 取第一片严格小于。该片号不保证取得全局最小距离。空目标正常交付空表。
/// @complexity L 为两批总长、B 为实际异组盒对、J 为局部切点总数，
/// O((L+B) log(L+1)+J) 时间、O(L) 暂存。极端重叠时 B 可达两批长度之积。
/// @thread_safety 两批只读借用，独占同步暂存。输入、预算、检查失败或取消无部分结果。
pub fn route_clearance_hits_with_cancel<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, targets: &'a [ClearanceObstacle],
    cancel: CancellationToken<'_>,
) -> Result<RouteClearanceHits<'a>> {
    let outer = size_of::<(
        [&[RoutePiece]; 3], [RouteDomain; 3], [&[ClearanceObstacle]; 3], [CancellationToken<'_>; 3],
        [Result<RouteClearanceHits<'_>>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_route_clearance_hits(pieces, domain, targets, cancel, outer)
}

/// 在整条等宽圆端走线上筛查圆焊盘，按原序列出曾低于或达到各自净距下限的焊盘。
pub fn route_pad_clearance_hits<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, width_nm: u32, targets: &'a [RoutePadTarget],
) -> Result<RoutePadClearanceHits<'a>> {
    route_pad_clearance_hits_with_cancel(pieces, domain, width_nm, targets, CancellationToken::empty())
}

/// @brief 对整条走线与每个闭盘计算材料净距和该盘下限的比较，精确保留半纳米半径。
/// @pre 原路径非空且连续，Loop 必须闭合。两批长度适合 u32。直径、宽度和下限以整纳米输入。
/// @post 零宽或零直径无命中。存在严格低于下限的片时，取其中最小原片号。
/// 仅有等号时，取首个达到下限的片号。
/// 零下限时接触与覆盖均为 Equal。错误或取消不交付部分结果。
/// @complexity L 为两侧总长、B 为闭盒候选数。O((L+B) log(L+1)) 时间，O(L) 暂存。
/// 极端重叠时 B 可达两批长度之积。调用内同步独占，结果借用原输入。
pub fn route_pad_clearance_hits_with_cancel<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, width_nm: u32, targets: &'a [RoutePadTarget],
    cancel: CancellationToken<'_>,
) -> Result<RoutePadClearanceHits<'a>> {
    let outer = size_of::<(
        [&[RoutePiece]; 3], [RouteDomain; 3], [&[RoutePadTarget]; 3], [u32; 3],
        [CancellationToken<'_>; 3], [Result<RoutePadClearanceHits<'_>>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_route_pad_clearance_hits(
        pieces, domain, width_nm, targets, cancel, outer,
    )
}

/// 按原目标号列出与等宽圆端复合走线的材料净距低于或等于各自下限的全部目标。
pub fn route_round_clearance_hits<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, width_nm: u32, targets: &'a [RoundClearanceTarget],
) -> Result<RouteRoundClearanceHits<'a>> {
    route_round_clearance_hits_with_cancel(pieces, domain, width_nm, targets, CancellationToken::empty())
}

/// @brief 目标可以是圆盘、圆端直段、圆端弧和整圆周加宽后的材料。半纳米半径按实值保留。
/// @pre 同一坐标系，线宽和直径用 u32，下限用 u64，单位为纳米。两批长度适合 u32。
/// 路径非空且接续，Loop 必须闭合。零宽与零直径仍检查路径与每个目标支撑的有效性。
/// @post 零宽或零直径无命中。存在低于下限的片时给最小原片号，否则命中给首个等号片号。
/// 原片号仅见证比较类别。取消或失败没有部分值，结果存续期间借用两份输入。
/// @complexity L 为两批总长，B 为实际闭盒候选数。O((L+B) log(L+1)) 时间，O(L) 受控暂存
/// 加固定数值区，重叠退化时 B 可达两批长度之积。同步调用，不保留数值工作区。
pub fn route_round_clearance_hits_with_cancel<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, width_nm: u32, targets: &'a [RoundClearanceTarget],
    cancel: CancellationToken<'_>,
) -> Result<RouteRoundClearanceHits<'a>> {
    let outer = size_of::<(
        [&[RoutePiece]; 3], [RouteDomain; 3], [&[RoundClearanceTarget]; 3], [u32; 3],
        [CancellationToken<'_>; 3], [Result<RouteRoundClearanceHits<'_>>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_route_round_clearance_hits(
        pieces, domain, width_nm, targets, cancel, outer,
    )
}

/// 逐位置比较非空目标组的最小净距裕量和零。AtLeast 表示满足所有净距下限。
pub fn route_margin_profile<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, targets: &'a [ClearanceObstacle],
) -> Result<RouteMarginProfile<'a>> {
    route_margin_profile_with_cancel(pieces, domain, targets, CancellationToken::empty())
}

/// @brief 沿复合路径归并各目标的距离与各自阈值的比较，不作近似采样。
/// @pre 原路径与目标组均非空且各至多 u32::MAX 项，沿用单目标的接续与 P0 合同。
/// @post 保留各单对内部切点的并集。重合时采用最小原目标号的参数，接头保留两侧身份。
/// 只给最小裕量相对零的符号。失败、检查不通过或取消时没有部分解。
/// @complexity L 为两批总长、B 为相交闭盒对数、J 为内部出现数，
/// 时间 O((L+B) log(L+1)+J log(J+1))，受控暂存 O(L+J) 加按需数值字区。
/// @thread_safety 两批输入只读借用，独占本次暂存。结果存活期间原序号保持不变。
pub fn route_margin_profile_with_cancel<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, targets: &'a [ClearanceObstacle], cancel: CancellationToken<'_>,
) -> Result<RouteMarginProfile<'a>> {
    let outer = size_of::<(
        [&[RoutePiece]; 3], [RouteDomain; 3], [&[ClearanceObstacle]; 3], [CancellationToken<'_>; 3],
        [Result<RouteMarginProfile<'_>>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_route_margin_profile(pieces, domain, targets, cancel, outer)
}
