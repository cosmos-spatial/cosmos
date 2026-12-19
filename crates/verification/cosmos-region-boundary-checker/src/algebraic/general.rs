//! 从有理载体及二次端点构造一般精确圆盘外扩。
mod boundary_trace;
mod buffer;
mod boolean;
mod check;
mod convert;
mod erosion;
mod events;
mod evaluate;
mod generate;
mod geometry;
mod grid;
mod location;
mod metric;
mod nearest;
mod numbers;
mod packing;
mod point_buffer;
mod topology;
mod view;
mod wire_buffer;
#[cfg(test)]
mod tests;

pub use view::{AlgebraicArcView, AlgebraicBoundaryPieceView, AlgebraicRationalView, AlgebraicScalarPart,
    AlgebraicScalarView, AlgebraicSegmentView};
pub use boolean::{AlgebraicOperands, boolean_algebraic_regions, intersect_ordinary_algebraic};
pub use boolean::{PublishedRegionRef, RegionRelation, relate_published_regions};
pub use boolean::{RegionSeedSelection, published_region_at_points};
pub use boolean::{PublishedRegionConnectivity, RegionPieceComponents, RegionSelection, published_region_connectivity};
pub use boolean::{DiskBoundaryHit, RegionDiskTrace};
pub use boolean::{RegionRoundSegmentPlacements, RoundSegmentPlacement};
pub use boolean::{RegionRoundSegmentTrace, RoundSegmentBoundaryHit};
pub use boolean::{DiskBoundaryGap, RegionDiskGaps};
pub use boolean::{BoundaryGap, RegionRoundSegmentGaps};
pub use boolean::{RegionRoundSupportClearances, RoundSupportBoundaryClearance};
pub use boolean::{DiskPlacement, RegionDiskPlacements, RegionComponentLocation, RegionComponentLocations};
pub use boolean::{PublishedRegionLocationReport, published_region_location_report};
pub use boolean::{PublishedRoundBoundaryReport, published_round_boundary_report};
pub use boolean::{clip_wire_algebraic, intersect_wire_algebraic_ordinary};
pub use boolean::{intersect_published_boundaries, intersect_wire_published_boundary};
pub use boolean::{RegionCoverage, evaluate_published_mixed_chain, published_region_coverage};
pub use boolean::{
    PublishedMixedChainTrace, RegionChainSide, RegionChainSource, RegionChainSpan, RegionChainWrite,
    trace_published_mixed_chain,
};
pub use boolean::{PublishedRegionCoverageTrace, RegionCoverageSource, RegionCoverageSpan, trace_published_region_coverage};

pub use boolean::{PublishedWirePartition, WireBoundaryMatch, WireRegionSpan, partition_wire_by_region};
pub use boolean::{PublishedWireComponentPartition, WireComponentSpan, partition_wire_components};
pub use boolean::{PublishedWireSourcePartition, WireSourceSpan, trace_wire_sources};
pub use boolean::{PublishedWireSourceOrder, WireSourceVisit, WireVisitBoundary};
pub use boolean::{PublishedWireVisitReport, published_wire_visits};
pub use wire_buffer::{buffer_published_wire, publish_round_union};
pub use wire_buffer::{boolean_round_batches, intersect_round_batches_ordinary};
pub use wire_buffer::{PublishedRoundIntersectionTrace, RoundIntersectionCurve, RoundIntersectionPoint, trace_round_batches_intersection};
pub use wire_buffer::{PublishedRoundUnionTrace, RoundBoundarySpan, trace_published_round_union};
pub use wire_buffer::{PublishedRoundBooleanTrace, RoundBooleanSpan, RoundBoundarySources, trace_round_batches_boolean};
pub use point_buffer::buffer_published_points;
pub use grid::{GridArithmetic, GridScalar};
pub use erosion::{PublishedErosion,PublishedErosionCurves,PublishedErosionPoints,erode_published_region};
pub use metric::scene;
pub use metric::{AlgebraicDistanceSource, AlgebraicMetricDistanceNm, AlgebraicMetricExpression,
    AlgebraicMetricScalar, PublishedAlgebraicNearestPoints, algebraic_distance_borrowed_bytes,
    nearest_algebraic_published_points};
pub use metric::{AlgebraicProjectedInterval, AlgebraicProjectionGap, AlgebraicProjectedScalar,
    AlgebraicProjectionFrameView, PublishedAlgebraicProjection, project_published_algebraic_region};
pub use metric::algebraic_projection_ops;
pub use nearest::{DistanceNm, DistanceSource, PublishedNearestPoints, nearest_published_points, ordinary_distance_borrowed_bytes};
pub use nearest::{OffsetDistanceNm, OffsetDistanceOperands, OffsetNearestCoordinate, OffsetSquaredDistance,
    PublishedOffsetNearestPoints, nearest_offset_published_points, nearest_offset_with_resident_control};
pub(super) use packing::Packed;
pub(super) use location::locate;
pub(super) use convert::convert;

use crate::{PublishedRegion,error::{cancel_at,capacity_error,observe},region_boolean::WORKING_SET_LIMIT};
use cosmos_foundation::{CancellationState,CancellationToken,ErrorStage,Result};
use cosmos_runtime::{ResourceLedger,resource_entry_control_cost,shared_result_control_cost};
use super::PublishedAlgebraicRegion;
use core::mem::size_of;

/// @brief 旧线弧区域与闭圆盘的精确 Minkowski 和。
/// @pre source 为已独立签发的 Region，半径单位为整纳米。
/// @post 成功结果持有独立、已核对的解析边界，并增持同次已核原料供闭圆盘外扩量测。
/// @complexity N 为生成闭片数，K 为闭盒候选数。排序和闭盒枚举使用
/// O((N+K)log(N+K+1)) 量级的比较或索引操作，另按实际分量探测命中和位长收费。
/// @thread_safety 调用期间源结果只读。所有工作和冻结载荷在单账中先申请后使用，
/// 各暂存归还后再观察最终取消，取消或失败不交付半成品。
pub fn offset_published_region(
    source:&PublishedRegion, radius:u32, cancel:CancellationToken<'_>,
) -> Result<PublishedAlgebraicRegion> {
    offset_published_region_with_outer_control(source,radius,cancel,0)
}

/// 精确外扩并计入仍存活的上层费用。空源只读取原区域头部。
pub fn offset_published_region_with_outer_control(
    source:&PublishedRegion, radius:u32, cancel:CancellationToken<'_>, outer:u64,
) -> Result<PublishedAlgebraicRegion> {
    observe(cancel)?;
    if source.edge_count()==0 {
        let borrowed = size_of::<(PublishedRegion,CancellationState)>() as u64;
        let fixed = (size_of::<([&PublishedRegion; 3],[u32; 3],[CancellationToken<'_>; 3],
            [Result<PublishedAlgebraicRegion>; 3],ResourceLedger,Result<ResourceLedger>,[u64; 4])>() as u64)
            .checked_add(outer).ok_or_else(capacity_error)?;
        let ledger = ResourceLedger::new(borrowed,fixed,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
        ledger.seal()?;
        return Ok(PublishedAlgebraicRegion::empty_offset(radius));
    }
    let borrowed = source.borrowed_bytes()?.checked_add(size_of::<CancellationState>() as u64).ok_or_else(capacity_error)?;
    let fixed = controls()?.checked_add(outer).ok_or_else(capacity_error)?;
    let ledger = ResourceLedger::new(borrowed,fixed,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
    execute(source,radius,cancel,&ledger,||{})
}

fn execute(
    source:&PublishedRegion,radius:u32,cancel:CancellationToken<'_>,ledger:&ResourceLedger,before_commit:impl FnOnce(),
) -> Result<PublishedAlgebraicRegion> {
    let result = prepare(source,radius,cancel,ledger).and_then(|prepared| {
        // 与通过构造块及实际边界核验的同一不可变源绑定，无新增原料页。
        let source = source.try_retain()?;
        before_commit();
        observe(cancel)?;
        let words = prepared.finish_for_return().map_err(|(error,_)| error)?;
        Ok(PublishedAlgebraicRegion::from_general_offset(words,source,radius))
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    source:&PublishedRegion, radius:u32, cancel:CancellationToken<'_>, ledger:&'l ResourceLedger,
) -> Result<cosmos_runtime::PreparedResult<'l,u32>> {
    let mut geometry = geometry::Geometry::new(ledger,cancel)?;
    let fragments = generate::Fragments::generate(source,radius,&mut geometry,ledger)?;
    prepare_fragments(source,radius,&mut geometry,&fragments,ledger)
}

fn prepare_fragments<'l>(
    source:&PublishedRegion,radius:u32,geometry:&mut geometry::Geometry<'l, '_>,
    fragments:&generate::Fragments<'l>,ledger:&'l ResourceLedger,
) -> Result<cosmos_runtime::PreparedResult<'l,u32>> {
    let cancel=geometry.eval.cancel;
    check::blocks(geometry,source,radius,fragments,ledger)?;
    prepare_positive_blocks(geometry,fragments,ledger,cancel)
}

fn prepare_positive_blocks<'l>(
    geometry:&mut geometry::Geometry<'l, '_>,fragments:&generate::Fragments<'l>,
    ledger:&'l ResourceLedger,cancel:CancellationToken<'_>,
) -> Result<cosmos_runtime::PreparedResult<'l,u32>> {
    with_prepared_boundary(geometry,fragments,ledger,cancel,|_,_,_,_,ready| Ok(ready))
}

/// 只在冻结的规范片与游程、真实后继和实际覆盖全部核对之后，允许同账消费来源。
fn with_prepared_boundary<'l,T>(
    geometry:&mut geometry::Geometry<'l, '_>,fragments:&generate::Fragments<'l>,
    ledger:&'l ResourceLedger,cancel:CancellationToken<'_>,
    consume: impl FnOnce(&geometry::Geometry<'l, '_>, &events::Arrangement<'l>,
        &topology::Boundary<'l>, &topology::Runs<'l>, cosmos_runtime::PreparedResult<'l,u32>) -> Result<T>,
) -> Result<T> {
    let construct=cancel_at(ErrorStage::CandidateConstruction);
    let validate=cancel_at(ErrorStage::CandidateValidation);
    let arrangement = events::Arrangement::construct(geometry,fragments,ledger).map_err(construct)?;
    check::embedding(geometry,fragments,&arrangement,ledger).map_err(validate)?;
    let coverage = topology::Coverage::build(geometry,fragments,&arrangement,ledger).map_err(construct)?;
    coverage.verify(geometry,&arrangement,fragments,ledger).map_err(validate)?;
    let boundary = topology::Boundary::extract(&arrangement,&coverage,ledger,cancel).map_err(construct)?;
    let runs=topology::Runs::coalesce(geometry,fragments,&arrangement,&coverage,&boundary,ledger).map_err(construct)?;
    let ready = packing::prepare(geometry,fragments,&arrangement,&coverage,&boundary,&runs,ledger)
        .map_err(construct)?;
    consume(geometry,&arrangement,&boundary,&runs,ready)
}

fn controls() -> Result<u64> {
    // 最多四层底域符号递归、一个私有运算区、两侧分量连接及上一层存活控制。
    let local = size_of::<(
        [cosmos_numeric::FieldStorage<'_,22>;8],[[Option<cosmos_numeric::RationalRef<'_,'_>>;16];16],
        [cosmos_runtime::BudgetedScratch<'_,usize>;32],
        // 独立环序、绝对锚及扇区核验分别重借生产数据。这里计核验峰值的额外控制槽。
        [cosmos_runtime::BudgetedScratch<'_,usize>;8], [buffer::Buffer<'_,usize>;4],
        geometry::Geometry<'_,'_>,generate::Fragments<'_>,events::Arrangement<'_>,
        topology::Coverage<'_>,topology::Boundary<'_>,[usize;256],
        [PublishedRegion; 2], [PublishedAlgebraicRegion; 2],
    )>() as u64;
    local.checked_add(resource_entry_control_cost::<u32>()?)
        .and_then(|n| n.checked_add(shared_result_control_cost::<u32>().ok()?)).ok_or_else(capacity_error)
}
