//! 按本次定位的点直接选取平面材料，编号不会在不同区域之间流转。
use crate::{AlgebraicRegion, CancellationToken, RegionRef, Result};
use core::mem::size_of;
pub use cosmos_region_boundary_checker::RegionSeedSelection;
use cosmos_region_boundary_checker::published_region_at_points;

/// @brief 在同一普通或代数区域上按点选取开分量闭包、闭材料、孔或填孔后的结果。
/// @pre P0 点与区域在同一坐标系内。取闭材料允许边界点，取开分量或孔要求严格内点。
/// @post 重复命中按集合解释。空提取返回空集，空指定填孔保留原集合。全填不接受点。
/// 定位后首个位置不适用报 ContractMismatch 和原序号。失败不交付部分区域。
/// @complexity 一次连通、一次批量定位和一次选面，另计真实候选、位长和点数线性暂存。
/// 全填跳过点定位。嵌套和稠密候选可能二次。所有边界保留精确解析表示。
/// @thread_safety 同步只读，返回值独立于原区域与点数组，工作区仅供本次使用。
pub fn select_region_at_points<'a>(
    region: impl Into<RegionRef<'a>>, request: RegionSeedSelection<'_>,
) -> Result<AlgebraicRegion> {
    select_region_at_points_with_cancel(region, request, CancellationToken::empty())
}

/// 可取消版。计算期间和交付前均观察取消，原材料不变。
pub fn select_region_at_points_with_cancel<'a>(
    region: impl Into<RegionRef<'a>>, request: RegionSeedSelection<'_>, cancel: CancellationToken<'_>,
) -> Result<AlgebraicRegion> {
    with_outer(region.into(), request, cancel, 0)
}

pub(crate) fn with_outer(
    region: RegionRef<'_>, request: RegionSeedSelection<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<AlgebraicRegion> {
    let fixed = crate::bridge::with_control(outer, size_of::<(
        [RegionRef<'_>; 4], [RegionSeedSelection<'_>; 4], [CancellationToken<'_>; 4],
        [Result<AlgebraicRegion>; 5], [usize; 8],
    )>())?;
    published_region_at_points(region.published(), request, cancel, fixed).map(AlgebraicRegion)
}
