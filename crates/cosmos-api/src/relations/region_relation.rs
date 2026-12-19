use crate::{CancellationToken, Region, RegionIntersectionDimension, Result};
use cosmos_region_boundary_checker::intersection_dimension_published_regions_with_outer_control;
use core::mem::size_of;

mod input;
pub(crate) mod connectivity;
pub(crate) mod seed_selection;
pub use seed_selection::{RegionSeedSelection, select_region_at_points, select_region_at_points_with_cancel};
pub(crate) mod location_report;
pub use location_report::{RegionLocationReport, locate_region_components, locate_region_components_with_cancel};
pub(crate) mod round_boundary;
pub use round_boundary::{RoundBoundaryReport, trace_round_boundary, trace_round_boundary_with_cancel};
mod round_supports;
pub use round_supports::{RegionRoundSupportGaps, RegionRoundSupportPlacements, RoundSupportPlacement};
pub use round_supports::{RegionRoundSupportTrace, RoundSupportBoundaryHit};
pub use round_supports::{RegionRoundSupportClearances, RoundSupportBoundaryClearance};
mod partition;
pub use partition::{WireRegionPartition, WireRegionSpan, WireBoundaryMatch};
pub use connectivity::{RegionConnectivity, RegionPieceComponents, RegionSelection, region_connectivity, region_connectivity_with_cancel};
pub use connectivity::{DiskBoundaryHit, RegionDiskTrace};
pub use connectivity::{RegionRoundSegmentPlacements, RoundSegmentPlacement};
pub use connectivity::{RegionRoundSegmentTrace, RoundSegmentBoundaryHit};
pub use connectivity::{DiskBoundaryGap, RegionDiskGaps};
pub use connectivity::{BoundaryGap, RegionRoundSegmentGaps};
pub use connectivity::{DiskPlacement, RegionDiskPlacements, RegionComponentLocation, RegionComponentLocations, WireComponentPartition, WireComponentSpan};
mod wire_run;
pub use wire_run::WireSourceRun;
mod wire_transition;
mod wire_junction;
pub use wire_transition::WireSourceTransition;
pub use wire_junction::WireSourceJunction;
pub(crate) mod wire_visits;
pub use wire_visits::{WireVisitReport, trace_wire_visits, trace_wire_visits_with_cancel};
mod wire_visit_runs;
pub use wire_visit_runs::WireVisitRuns;
mod wire_sources;
pub use wire_sources::{WireSourcePartition, WireSourceSpan, WireSourceOrder, WireSourceVisit, WireVisitBoundary, WireSourceRuns};
pub use input::RegionRef;
pub use cosmos_region_boundary_checker::RegionRelation;
use cosmos_region_boundary_checker::{PublishedRegionRef, relate_published_regions};

/// @brief 对两份已发布闭材料，求内部、边界、外部两两相交的最高维。
/// @param left 行对应的材料。@param right 列对应的材料。均可直接传区域引用。
/// @return 空材料合法。精确容量不足、工作集超限或核验失败时返回原错误。
/// @complexity 一次解析共同排列，附加时间与实际顶点、原子及经过数之和成正比。
/// @thread_safety 只读借用限本次调用。结果内联，无输入引用、几何载荷或后台任务。
pub fn relate_regions<'a>(
    left: impl Into<RegionRef<'a>>, right: impl Into<RegionRef<'a>>,
) -> Result<RegionRelation> {
    relate_regions_with_cancel(left.into(), right.into(), CancellationToken::empty())
}

/// 可取消的九格关系查询。清理暂存后再观察提交前取消，失败不返回部分矩阵。
pub fn relate_regions_with_cancel<'a>(
    left: impl Into<RegionRef<'a>>, right: impl Into<RegionRef<'a>>, cancel: CancellationToken<'_>,
) -> Result<RegionRelation> {
    relate_with_outer(left.into(), right.into(), cancel, 0)
}

/// 统一核对外部控制与本层预算。下层接收左右实际借用并集及一次取消状态。
pub(crate) fn relate_with_outer(
    left: RegionRef<'_>, right: RegionRef<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<RegionRelation> {
    let fixed = size_of::<(
        [[RegionRef<'_>; 2]; 4], [[PublishedRegionRef<'_>; 2]; 2],
        [CancellationToken<'_>; 3], [Result<RegionRelation>; 3], u64,
    )>();
    let fixed = crate::bridge::with_control(outer, fixed)?;
    relate_published_regions([left.published(), right.published()], cancel, fixed)
}

/// 查询两个闭区域普通交的最高维。空集、点、曲段和面积分别返回独立枚举值。
///
/// 两个完整规范圆盘直接比较精确圆心距；一般区域从同一份经过核验的排列判读。
/// 查询只返回维度值，省去构造分维载荷。
pub fn intersection_dimension(a: &Region, b: &Region) -> Result<RegionIntersectionDimension> {
    intersection_dimension_with_cancel(a, b, CancellationToken::empty())
}

/// 可取消的最高维查询。取消、容量、核验或预算错误从本次查询返回。
pub fn intersection_dimension_with_cancel(
    a: &Region, b: &Region, cancel: CancellationToken<'_>,
) -> Result<RegionIntersectionDimension> {
    let control = size_of::<(
        [[&Region; 2]; 3], [CancellationToken<'_>; 3], [Result<RegionIntersectionDimension>; 3],
        [Result<bool>; 2], u64,
    )>() as u64;
    intersection_dimension_published_regions_with_outer_control(&a.0, &b.0, cancel, control)
}

/// 两份闭区域至少共享一个点时为真。沿最高维查询路径计算。
pub fn intersects(a: &Region, b: &Region) -> Result<bool> {
    intersects_with_cancel(a, b, CancellationToken::empty())
}

/// 可取消的闭区域相交查询。
pub fn intersects_with_cancel(a: &Region, b: &Region, cancel: CancellationToken<'_>) -> Result<bool> {
    Ok(intersection_dimension_with_cancel(a, b, cancel)? != RegionIntersectionDimension::Empty)
}

/// 普通交非空且最高维为点或曲段时为真。沿最高维查询路径计算。
pub fn touches(a: &Region, b: &Region) -> Result<bool> {
    touches_with_cancel(a, b, CancellationToken::empty())
}

/// 可取消的仅接触查询。
pub fn touches_with_cancel(a: &Region, b: &Region, cancel: CancellationToken<'_>) -> Result<bool> {
    Ok(matches!(
        intersection_dimension_with_cancel(a, b, cancel)?,
        RegionIntersectionDimension::Point | RegionIntersectionDimension::Curve
    ))
}
