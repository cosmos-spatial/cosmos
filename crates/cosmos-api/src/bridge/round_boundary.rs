//! C 批量边界间距。两阶段共用原材料，返回表只借用该次连通查询。
use crate::{CancellationToken, RegionConnectivity, RegionRef, RegionRoundSupportGaps, Result, RoundSupport};

/// outer 已扣除目标，仍含支撑转换表的完整容量与已登记取消状态。
/// 目录生命周期由实际区域约束，后续只能在该目录自身绑定的目标上测距。
pub fn boundary_connectivity<'a>(
    region: RegionRef<'a>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<RegionConnectivity<'a>> {
    let outer = super::with_state_covered(outer, cancel)?;
    crate::region_relation::connectivity::with_outer(region, cancel, outer)
}

/// outer 已扣除同一目标与有效支撑，仍含转换余量和已登记取消状态。
/// 原生入口计入目录本体、实际目录分配、目标、有效支撑及取消状态。失败不交付结果。
pub fn round_boundary_gaps<'a>(
    index: &'a RegionConnectivity<'_>, supports: &[RoundSupport], limit_nm: u32, outer: u64,
    cancel: CancellationToken<'_>,
) -> Result<RegionRoundSupportGaps<'a>> {
    let outer = super::with_state_covered(outer, cancel)?;
    index.round_gaps_with_outer(supports, limit_nm, cancel, outer)
}

/// 首尾和原片分量共用与普通定位相同的已核只读表。仅供 Bridge 在有效借用期间读取。
pub use cosmos_region_boundary_checker::PublishedRegionLocationReport as LocationTable;

pub fn point_locations(report: &crate::RegionLocationReport) -> &LocationTable { &report.0 }
pub fn round_endpoints(report: &crate::RoundBoundaryReport) -> &LocationTable { report.0.endpoints() }

/// outer 已扣除同一目标及有效支撑，仍含转换余量与已登记取消状态。
/// 在同次连通查询内构造全部表。只向调用方移交自持报告。
pub fn trace_round_boundary(
    region: RegionRef<'_>, items: &[RoundSupport], limit_nm: u32, outer: u64, cancel: CancellationToken<'_>,
) -> Result<crate::RoundBoundaryReport> {
    let outer = super::with_state_covered(outer, cancel)?;
    crate::region_relation::round_boundary::with_outer(region, items, limit_nm, cancel, outer)
}

/// 仅供本报告仍存活时在 Bridge 登记实际申请与共享控制。
pub fn round_boundary_ranges(report: &crate::RoundBoundaryReport) -> Result<[[usize;2];8]> {
    report.0.borrowed_allocation_ranges()
}
