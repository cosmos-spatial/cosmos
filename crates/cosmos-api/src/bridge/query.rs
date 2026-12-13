//! 在原生精确入口中并入 C 调用仍活的借用和外层控制。
use super::{with_control};
use crate::{CancellationToken,
    AlgebraicRegion, ContourRelationReport, DirectedContour, FillRule, LineProjection,
    LineProjectionFrame, Point, PointRegionDistances, Region, RegionCoordinate, RegionInstruction,
    RegionIntersectionDimension, RegionMeasure, RegionPointLocation, RegionPointLocations,
    RegionSimilarity, Result, WireIntersectionDimension, WireLength, WireSet,
    bridge::{GridScalar, MaterialBooleanOperation},
};
use cosmos_region_boundary_checker as region;
use cosmos_support_checker as support;
use core::mem::size_of;
pub use cosmos_region_boundary_checker::IndexedPointRegionDistances;

const CONTROL: usize = size_of::<(
    [Result<Region>; 4], [Result<PointRegionDistances>; 4], [Result<RegionPointLocations>; 4],
    [Result<LineProjection>; 4], [Option<ContourRelationReport>; 4],
    [RegionSimilarity<'_>; 3], [LineProjectionFrame<'_>; 3], [usize; 48],
)>();

/// 两个实际材料借用仅限本次调用。outer 已扣除区域并集，仍含取消状态。
/// 共同排列后按真实原子、经过和顶点计，结果内联。失败不交付部分矩阵。
pub fn relate_regions(
    left: crate::RegionRef<'_>, right: crate::RegionRef<'_>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<crate::RegionRelation> {
    let outer = super::with_state_covered(outer, cancel)?;
    crate::relations::region_relation::relate_with_outer(left, right, cancel, outer)
}

pub fn region_dimension(a: &Region, b: &Region, outer: u64, cancel: CancellationToken<'_>) -> Result<RegionIntersectionDimension> {
    region::intersection_dimension_published_regions_with_resident_control(&a.0, &b.0, cancel, with_control(outer, CONTROL)?)
}

pub fn wire_dimension(a: &WireSet, b: &WireSet, outer: u64, cancel: CancellationToken<'_>) -> Result<WireIntersectionDimension> {
    let outer = super::with_state_covered(outer, cancel)?;
    support::intersection_dimension_published_supports_with_outer_control(&a.0, &b.0, cancel, with_control(outer, CONTROL)?)
}

pub fn boundary(region: &Region, outer: u64, cancel: CancellationToken<'_>) -> Result<WireSet> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::boundary_support_published_region_with_outer_control(&region.0, cancel, with_control(outer, CONTROL)?).map(WireSet)
}

pub fn locate(region: &Region, point: Point, outer: u64, cancel: CancellationToken<'_>) -> Result<RegionPointLocation> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::locate_region(&region.0, point, cancel, with_control(outer, CONTROL)?)
}

pub fn locate_algebraic(region: &AlgebraicRegion, point: Point, outer: u64, cancel: CancellationToken<'_>) -> Result<RegionPointLocation> {
    let outer = if matches!(region.boundary_piece(0), Some(crate::AlgebraicBoundaryPiece::Expanded)) {
        super::with_state_covered(outer, cancel)?
    } else {
        outer
    };
    region.locate_with_outer_control(point, cancel, with_control(outer, CONTROL)?)
}

pub fn locate_batch(region: &Region, points: &[Point], outer: u64, cancel: CancellationToken<'_>) -> Result<RegionPointLocations> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::locate_region_batch(&region.0, points, cancel, with_control(outer, CONTROL)?)
}

pub fn locate_contours(
    contours: &[&[Point]], fill: FillRule, points: &[Point], outer: u64, cancel: CancellationToken<'_>,
) -> Result<RegionPointLocations> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::locate_filled_contours_batch(contours, fill, points, cancel, with_control(outer, CONTROL)?)
}

pub fn contour_relation(contours: &[DirectedContour<'_>], cross: bool, outer: u64, cancel: CancellationToken<'_>) -> Result<Option<ContourRelationReport>> {
    let outer = super::with_state_covered(outer, cancel)?;
    let control = with_control(outer, CONTROL)?;
    if cross {
        support::recognize_integer_cross_contour_relation(contours, cancel, control).map(|v| v.report())
    } else {
        support::recognize_integer_self_relation(contours, cancel, control).map(|v| v.report())
    }
}

pub fn nearest(region: &Region, points: &[Point], boundary: bool, outer: u64, cancel: CancellationToken<'_>) -> Result<PointRegionDistances> {
    let outer = super::with_state_covered(outer, cancel)?;
    let control = with_control(outer, CONTROL)?;
    if boundary {
        region::distance_to_published_boundary(&region.0, points, cancel, control)
    } else {
        region::distance_to_published_region(&region.0, points, cancel, control)
    }
}

pub fn index_nearest(value: PointRegionDistances, outer: u64, cancel: CancellationToken<'_>) -> Result<IndexedPointRegionDistances> {
    let outer = super::with_state_covered(outer, cancel)?;
    IndexedPointRegionDistances::new(value, cancel, with_control(outer, CONTROL)?)
}

pub fn boolean_many(
    inputs: &[&Region], operation: MaterialBooleanOperation, input_bytes: u64, outer: u64, covered: u64, cancel: CancellationToken<'_>,
) -> Result<Region> {
    region::boolean_many_published_regions_with_covered(
        inputs.iter().map(|region| &region.0), operation, cancel, input_bytes, with_control(outer, CONTROL)?, covered,
    ).map(Region)
}

pub fn region_chain(
    seed: &Region, inputs: &[RegionInstruction<'_>], input_bytes: u64, outer: u64, covered: u64, cancel: CancellationToken<'_>,
) -> Result<Region> {
    region::evaluate_published_region_chain_with_covered(
        &seed.0, inputs.iter().map(|step| (step.operation, &step.operand.0)),
        cancel, input_bytes, with_control(outer, CONTROL)?, covered,
    ).map(Region)
}

/// 按给定顺序执行混合链，交付自持的精确正则材料。空链也保留种子的几何。
/// 下层对所有借用区域、有效指令和取消状态统一计量。outer 已移交前两项，仍含状态。
/// 输入只在本次调用中借用。一次完整排列，预算或取消失败不交付中间结果。
pub fn mixed_region_chain<'a>(
    seed: crate::RegionRef<'a>, steps: &[crate::MixedRegionInstruction<'a>], outer: u64, cancel: CancellationToken<'_>,
) -> Result<AlgebraicRegion> {
    let outer = super::with_state_covered(outer, cancel)?;
    crate::operations::region_batch::mixed_chain_with_outer(seed, steps, cancel, outer)
}

/// 混合链追溯与直接交付的指令顺序和接账相同。额外保存有向子片的来源与双侧赋值。
/// 只读至同步返回。按成品实际经过、来源和排序计费。取消或失败不交付部分结果。
pub fn trace_mixed_region_chain<'a>(
    seed: crate::RegionRef<'a>, steps: &[crate::MixedRegionInstruction<'a>], outer: u64, cancel: CancellationToken<'_>,
) -> Result<crate::MixedRegionChainTrace> {
    let outer = super::with_state_covered(outer, cancel)?;
    crate::operations::mixed_chain_trace::trace_with_outer(seed, steps, cancel, outer)
}

/// 整体登记区域、目录和必要切点。借用有效期不超过报告。
pub fn mixed_chain_trace_ranges(trace: &crate::MixedRegionChainTrace) -> Result<[[usize; 2]; 8]> {
    trace.0.borrowed_allocation_ranges()
}

/// 报告移交前预检原区域的四个物理范围。
pub fn mixed_chain_region_ranges(trace: &crate::MixedRegionChainTrace) -> Result<[[usize; 2]; 4]> {
    trace.0.region().borrowed_allocation_ranges()
}

/// 按开面覆盖层数选择精确区域，重复位置分别计层。外层已扣除有效输入和区域借用，
/// 保留取消状态。同步按实际分组、排列和位长计，空族得空，取消或失败无输出。
pub fn region_coverage(
    inputs: &[crate::RegionRef<'_>], rule: crate::RegionCoverage, outer: u64, cancel: CancellationToken<'_>,
) -> Result<AlgebraicRegion> {
    let outer = super::with_state_covered(outer, cancel)?;
    crate::operations::region_batch::coverage_with_outer(inputs, rule, cancel, outer)
}

/// 同一层数规则下追溯成品两侧深度和正长来源，另计实际经过、位置和排序。
/// 借用与接账同直接选面，结果及目录共同交付或共同失败。
pub fn trace_region_coverage(
    inputs: &[crate::RegionRef<'_>], rule: crate::RegionCoverage, outer: u64, cancel: CancellationToken<'_>,
) -> Result<crate::RegionCoverageTrace> {
    let outer = super::with_state_covered(outer, cancel)?;
    crate::operations::region_coverage_trace::trace_with_outer(inputs, rule, cancel, outer)
}

/// 只借用报告仍持有的几何、目录与切点实际范围。
pub fn coverage_trace_ranges(trace: &crate::RegionCoverageTrace) -> Result<[[usize; 2]; 8]> {
    trace.0.borrowed_allocation_ranges()
}

/// 移出成品之前核对区域部分登记。
pub fn coverage_region_ranges(trace: &crate::RegionCoverageTrace) -> Result<[[usize; 2]; 4]> {
    trace.0.region().borrowed_allocation_ranges()
}

pub fn transform(region: &Region, transform: RegionSimilarity<'_>, outer: u64, cancel: CancellationToken<'_>) -> Result<Region> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::transform_published_region(&region.0, transform, cancel, with_control(outer, CONTROL)?).map(|(v, _)| Region(v))
}

pub fn project_region(region: &Region, frame: LineProjectionFrame<'_>, outer: u64, cancel: CancellationToken<'_>) -> Result<LineProjection> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::project_published_region(&region.0, frame, cancel, with_control(outer, CONTROL)?).map(|(v, _)| v)
}

pub fn project_wire(wire: &WireSet, frame: LineProjectionFrame<'_>, outer: u64, cancel: CancellationToken<'_>) -> Result<LineProjection> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::project_published_wire(&wire.0, frame, cancel, with_control(outer, CONTROL)?).map(|(v, _)| v)
}

pub use region::ProjectionPart;

// 桥接按 SDK 包裹本体扣除内联字节，下层按实际发布本体重计。布局变化应在编译时阻断。
const _: () = {
    assert!(size_of::<Region>() == size_of::<region::PublishedRegion>());
    assert!(size_of::<AlgebraicRegion>() == size_of::<region::PublishedAlgebraicRegion>());
    assert!(size_of::<WireSet>() == size_of::<support::PublishedSupport>());
};

fn projection_outer(outer: u64, cancel: CancellationToken<'_>) -> Result<u64> {
    let extra = size_of::<(
        [ProjectionPart<'_>; 6], [Result<(LineProjection, crate::LineProjectionCost)>; 3],
        [CancellationToken<'_>; 4], [usize; 12],
    )>();
    with_control(super::with_state_covered(outer, cancel)?, CONTROL + extra)
}

// 上层仍持有两个句柄对应的借用和转换结果。取消状态的实占只移交一次。
const PAIR_CONTROL: usize = CONTROL + size_of::<(
    [&LineProjection; 6], [CancellationToken<'_>; 4], [u64; 8],
    [Result<(Option<core::cmp::Ordering>, crate::LineProjectionCost)>; 3],
    [Result<(LineProjection, crate::LineProjectionCost)>; 3],
)>();

/// 两个只读投影的最小间距与整纳米限值比较。任一为空则无最近对。
/// outer 已扣除投影本体和存储，仍含取消状态。下层负责同帧校验及最终取消观察。
pub fn compare_projection_gap(
    left: &LineProjection, right: &LineProjection, limit_nm: u64, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Option<core::cmp::Ordering>> {
    let fixed = with_control(super::with_state_covered(outer, cancel)?, PAIR_CONTROL)?;
    region::compare_projection_gap(left, right, limit_nm, cancel, fixed).map(|(value, _)| value)
}

/// 同帧最近段独立持有帧和端点，空输入也返回有效空投影。outer 与比较入口同义。
/// 两项入口均为同步线性扫描，另计精确运算位长，取消或预算失败无部分结果。
pub fn closest_projection_span(
    left: &LineProjection, right: &LineProjection, outer: u64, cancel: CancellationToken<'_>,
) -> Result<LineProjection> {
    let fixed = with_control(super::with_state_covered(outer, cancel)?, PAIR_CONTROL)?;
    region::closest_projection_span(left, right, cancel, fixed).map(|(value, _)| value)
}

/// 同帧闭投影的并。两个句柄可指向同一投影，outer 已扣除实际参与的投影，仍含取消状态。
/// 同步线性归并，保留自持的原帧与闭占用。预算失败或取消无输出。
pub fn unite_projections(
    a: &LineProjection, b: &LineProjection, outer: u64, cancel: CancellationToken<'_>,
) -> Result<LineProjection> {
    let fixed = with_control(super::with_state_covered(outer, cancel)?, PAIR_CONTROL)?;
    region::unite_projections(a, b, cancel, fixed).map(|(value, _)| value)
}

/// 同帧闭投影的普通交，单点接触保留。借用、成本与失败规则同 unite_projections。
pub fn intersect_projections(
    a: &LineProjection, b: &LineProjection, outer: u64, cancel: CancellationToken<'_>,
) -> Result<LineProjection> {
    let fixed = with_control(super::with_state_covered(outer, cancel)?, PAIR_CONTROL)?;
    region::intersect_projections(a, b, cancel, fixed).map(|(value, _)| value)
}

/// 同一直线精确换帧。原投影和目标帧的幅值由下层重计，描述及取消状态仍在 outer 中。
/// 只读借用至返回，反向时重排。按区间线性次精确运算，错误或取消不移交结果。
pub fn reframe_projection(
    source: &LineProjection, frame: LineProjectionFrame<'_>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<LineProjection> {
    region::reframe_projection(source, frame, cancel, projection_outer(outer, cancel)?).map(|(v, _)| v)
}

pub fn project_part(
    part: ProjectionPart<'_>, frame: LineProjectionFrame<'_>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<LineProjection> {
    part.project(frame, cancel, projection_outer(outer, cancel)?).map(|(value, _)| value)
}

pub fn project_ordinary(
    report: &crate::OrdinaryIntersection, frame: LineProjectionFrame<'_>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<LineProjection> {
    region::project_ordinary_parts(&report.area().0, report.contact_curves(), report.isolated_points(),
        frame, cancel, projection_outer(outer, cancel)?).map(|(value, _)| value)
}

pub fn project_wire_intersection(
    report: &crate::WireIntersection, frame: LineProjectionFrame<'_>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<LineProjection> {
    region::project_wire_parts(&report.curves().0, report.isolated_points(),
        frame, cancel, projection_outer(outer, cancel)?).map(|(value, _)| value)
}

pub fn measure_region(region: &Region, width_bits: u32, outer: u64, cancel: CancellationToken<'_>) -> Result<RegionMeasure> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::measure_published_region(&region.0, width_bits, cancel, with_control(outer, CONTROL)?).map(|(v, _)| v)
}

pub fn measure_wire(wire: &WireSet, width_bits: u32, outer: u64, cancel: CancellationToken<'_>) -> Result<WireLength> {
    let outer = super::with_state_covered(outer, cancel)?;
    region::measure_published_wire(&wire.0, width_bits, cancel, with_control(outer, CONTROL)?).map(|(v, _)| v)
}

// 这些度量入口由下层计入实际取消状态。桥接仍承担借用、控制及成本结果的转换。
fn measure_outer(outer: u64, cancel: CancellationToken<'_>) -> Result<u64> {
    let local = size_of::<(
        [Result<(RegionMeasure, crate::MeasureCost)>; 2], [Result<(WireLength, crate::MeasureCost)>; 2],
        [CancellationToken<'_>; 3], [u64; 4],
    )>();
    with_control(super::with_state_covered(outer, cancel)?, CONTROL + local)
}

pub fn measure_algebraic_region(
    value: &AlgebraicRegion, width_bits: u32, outer: u64, cancel: CancellationToken<'_>,
) -> Result<RegionMeasure> {
    region::measure_algebraic_region(&value.0, width_bits, cancel, measure_outer(outer, cancel)?).map(|(v, _)| v)
}

pub fn measure_algebraic_curves(
    curves: &crate::ErosionCurves, width_bits: u32, outer: u64, cancel: CancellationToken<'_>,
) -> Result<WireLength> {
    region::measure_algebraic_curves(&curves.0, width_bits, cancel, measure_outer(outer, cancel)?).map(|(v, _)| v)
}

pub fn measure_projection(
    value: &LineProjection, width_bits: u32, outer: u64, cancel: CancellationToken<'_>,
) -> Result<WireLength> {
    region::measure_projection(value, width_bits, cancel, measure_outer(outer, cancel)?).map(|(v, _)| v)
}

pub fn measure_contact_curves(
    curves: &crate::ContactCurves, width_bits: u32, outer: u64, cancel: CancellationToken<'_>,
) -> Result<WireLength> {
    region::measure_published_contacts(curves, width_bits, cancel, measure_outer(outer, cancel)?).map(|(v, _)| v)
}

pub fn region_scalar(value: RegionCoordinate<'_>) -> GridScalar<'_> {
    GridScalar::Quadratic(value.into())
}

#[cfg(test)]
#[path = "projection_pair_tests.rs"]
mod projection_pair_tests;
