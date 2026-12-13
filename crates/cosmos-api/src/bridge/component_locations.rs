//! 批量定位的 C 受控工作集转接。只移交一次实际材料、有效点切片和取消状态。
use crate::{CancellationToken, Point, RegionLocationReport, RegionRef, Result};

/// outer 已扣除区域及有效点切片，仍含取消状态、点表容量余量和 C 层控制。
/// 同步做一次连通和批量定位。成功只交付两个冻结目录与计数，失败无报告。
pub fn locate_components(
    region: RegionRef<'_>, points: &[Point], outer: u64, cancel: CancellationToken<'_>,
) -> Result<RegionLocationReport> {
    let outer = super::with_state_covered(outer, cancel)?;
    crate::relations::region_relation::location_report::with_outer(region, points, cancel, outer)
}

/// 按点选择与批量定位有相同移交前件。选面复用该次连通目录，不接收外部编号。
pub fn select_region_at_points(
    region: RegionRef<'_>, request: crate::RegionSeedSelection<'_>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<crate::AlgebraicRegion> {
    let outer = super::with_state_covered(outer, cancel)?;
    crate::relations::region_relation::seed_selection::with_outer(region, request, cancel, outer)
}

/// 依次读出逐片目录和点位表的分配与控制。仅限报告存活期间在库内登记。
pub fn location_report_ranges(report: &RegionLocationReport) -> Result<[[usize; 2]; 4]> {
    report.0.borrowed_allocation_ranges()
}
