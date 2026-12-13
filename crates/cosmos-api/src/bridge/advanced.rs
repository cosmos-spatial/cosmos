use super::with_control;
use crate::{CancellationToken, AlgebraicRegion, CdtInput, ConvexInset, Disk, DiskContacts, Point, PointSet, Region,
    RegionParts, Result, RoundSegment, RoundSegmentClearances, RoundSupport, Triangulation, WireNetwork, WireSet};
use cosmos_region_boundary_checker::{
    PublishedAlgebraicRegion, build_published_wire_network, publish_disk_contacts, publish_disk_union,
    publish_round_segment_clearances, split_published_region,
};
use core::mem::size_of;

pub fn network(wire: &WireSet, outer: u64, cancel: CancellationToken<'_>) -> Result<WireNetwork> {
    let cost = size_of::<([&WireSet; 3], [Result<WireNetwork>; 3], [u64; 4])>();
    build_published_wire_network(&wire.0, cancel, with_control(outer, cost)?).map(WireNetwork)
}

pub fn network_ranges(network: &WireNetwork) -> Result<[[usize; 2]; 4]> {
    network.0.borrowed_allocation_ranges()
}

/// 面重建的内核账只计令牌控制，实际取消源仍随上层驻留计入。
pub fn face(network: &WireNetwork, index: usize, outer: u64, cancel: CancellationToken<'_>) -> Result<Region> {
    let cost = size_of::<([&WireNetwork; 3], [Result<Region>; 3], [usize; 4])>();
    network.0.face_region(index, cancel, with_control(outer, cost)?).map(Region)
}

pub fn polygonize(network: &WireNetwork, outer: u64, cancel: CancellationToken<'_>) -> Result<RegionParts> {
    let cost = size_of::<([&WireNetwork; 3], [Result<RegionParts>; 3], [u64; 4])>();
    network.0.polygonize(cancel, with_control(outer, cost)?).map(RegionParts)
}

pub fn merge_faces(network: &WireNetwork, outer: u64, cancel: CancellationToken<'_>) -> Result<Region> {
    let cost = size_of::<([&WireNetwork; 3], [Result<Region>; 3], [u64; 4])>();
    network.0.merge_bounded_faces(cancel, with_control(outer, cost)?).map(Region)
}

pub fn split(region: &Region, wire: &WireSet, outer: u64, cancel: CancellationToken<'_>) -> Result<RegionParts> {
    let cost = size_of::<([&Region; 3], [&WireSet; 3], [Result<RegionParts>; 3], [u64; 4])>();
    split_published_region(&region.0, &wire.0, cancel, with_control(outer, cost)?).map(RegionParts)
}

/// 复制与逐字核对共用调用方取消令牌，取消源的实际存储仍计入上层工作集。
pub fn part(parts: &RegionParts, index: usize, outer: u64, cancel: CancellationToken<'_>) -> Result<Region> {
    let cost = size_of::<([&RegionParts; 3], [Result<Region>; 3], [usize; 4])>();
    parts.0.extract(index, cancel, with_control(outer, cost)?).map(Region)
}

pub fn parts_allocation_bytes(parts: &RegionParts) -> u64 { parts.0.allocation_bytes() }

/// @brief 为同批点、直段、圆弧和整圆周构造各自按直径加宽的精确材料并集。
/// @pre outer 仍含外部原始行、转换容量余量、取消状态及上层控制，已排除有效转换行。
/// @post 只读借用至返回。内核按原号验证零径和正径项，结果自持，错误或取消无部分交付。
/// @complexity 批转换及验证线性，另计排列中的实际候选、事件、分量及精确位长。
pub fn round_union(input: &[RoundSupport], outer: u64, cancel: CancellationToken<'_>) -> Result<AlgebraicRegion> {
    let fixed = size_of::<(
        [&[RoundSupport]; 4], [Result<AlgebraicRegion>; 4], [Result<PublishedAlgebraicRegion>; 3],
        [CancellationToken<'_>; 4], [u64; 6],
    )>();
    let control = with_control(super::with_state_covered(outer, cancel)?, fixed)?;
    cosmos_region_boundary_checker::publish_round_union(input, cancel, control).map(AlgebraicRegion)
}

/// 两批分别取并后执行正则布尔，差为左减右。同步借用至返回。
/// outer 已扣除下层重计的有效转换行，仍含取消状态。候选和真实交点可达二次规模。
/// 输入、预算、几何错误或取消时不交付区域。
pub fn round_boolean(
    input: [&[RoundSupport]; 2], operation: crate::RegionBooleanOperation, outer: u64, cancel: CancellationToken<'_>,
) -> Result<AlgebraicRegion> {
    let outer = super::with_state_covered(outer, cancel)?;
    crate::operations::round_union::boolean_with_outer(input, operation, cancel, outer)
}

/// 两批完整闭交。同 round_boolean 的输入、借用与失败合同，额外按面外曲段和孤点计费。
pub fn round_intersection_all(
    input: [&[RoundSupport]; 2], outer: u64, cancel: CancellationToken<'_>,
) -> Result<crate::AlgebraicOrdinaryIntersection> {
    let outer = super::with_state_covered(outer, cancel)?;
    crate::operations::round_union::ordinary_with_outer(input, cancel, outer)
}

/// 同 round_intersection_all 的输入和计量移交，附带余曲与孤点的双侧原号。
/// 实际经过排序后按两列交付，不展开配对。失败或取消不交付部分几何或来源。
pub fn trace_round_intersection(
    input: [&[RoundSupport]; 2], outer: u64, cancel: CancellationToken<'_>,
) -> Result<crate::RoundIntersectionTrace> {
    let outer = super::with_state_covered(outer, cancel)?;
    crate::operations::round_origins::trace_with_outer(input, cancel, outer)
}

/// 普通交的三个几何所有者依次登记。原号目录不随几何移交，单独计算其全部字节。
/// 仅在报告存活期间用于库内槽登记。O(1) 读取，地址换算受检。
pub fn round_contact_storage(trace: &crate::RoundIntersectionTrace) -> Result<([[usize; 2]; 8], u64)> {
    let parts = trace.0.intersection();
    let [a, b, c, d] = parts.area.borrowed_allocation_ranges()?;
    let [e, f] = parts.curves.borrowed_allocation_ranges()?;
    let [g, h] = parts.points.borrowed_allocation_ranges()?;
    Ok(([a, b, c, d, e, f, g, h], trace.0.index_allocation_bytes()))
}

/// 两批圆端材料的共同面积由同次一般排列签发，无面积时没有游走。
pub fn round_contact_walk_count(trace: &crate::RoundIntersectionTrace) -> Result<usize> {
    let area = &trace.0.intersection().area;
    if area.piece_count() == 0 { return Ok(0); }
    area.general_walk_count().ok_or_else(|| crate::Error::new(crate::ErrorCode::InternalInvariantViolation))
}

/// 同 round_boolean 的左右批次及计量移交。结果自持精确边界、双侧原号和方向。
/// 另计子片来源排序及输出。失败与取消不交付部分几何或来源。
pub fn trace_round_boolean(
    input: [&[RoundSupport]; 2], operation: crate::RegionBooleanOperation, outer: u64, cancel: CancellationToken<'_>,
) -> Result<crate::RoundBooleanTrace> {
    let outer = super::with_state_covered(outer, cancel)?;
    crate::operations::round_boolean_trace::trace_with_outer(input, operation, cancel, outer)
}

/// 报告整体在上下文中的实际登记范围，借用至释放或移交。
pub fn round_boolean_trace_ranges(trace: &crate::RoundBooleanTrace) -> Result<[[usize; 2]; 8]> {
    trace.0.borrowed_allocation_ranges()
}

/// 移交双批成品时只保留区域的物理范围。
pub fn round_boolean_region_ranges(trace: &crate::RoundBooleanTrace) -> Result<[[usize; 2]; 4]> {
    trace.0.region().borrowed_allocation_ranges()
}

/// 追溯同一批支撑的外露边界，原号从零开始。输入和计量移交同 round_union。
/// 同步只读输入。正长子片的来源、切点与区域共同签发，失败或取消不移交部分结果。
/// 除并集的排列成本，另计外露经过的排序和真实输出量。
pub fn trace_round_union(
    input: &[RoundSupport], outer: u64, cancel: CancellationToken<'_>,
) -> Result<crate::RoundUnionTrace> {
    let fixed = size_of::<(
        [&[RoundSupport]; 4], [CancellationToken<'_>; 4], [u64; 6],
        [Result<crate::RoundUnionTrace>; 4], [Result<cosmos_region_boundary_checker::PublishedRoundUnionTrace>; 4],
    )>();
    let control = with_control(super::with_state_covered(outer, cancel)?, fixed)?;
    cosmos_region_boundary_checker::trace_published_round_union(input, cancel, control).map(crate::RoundUnionTrace)
}

/// 报告存活期间借用的完整物理范围。仅用于上下文登记。
pub fn round_trace_ranges(trace: &crate::RoundUnionTrace) -> Result<[[usize; 2]; 8]> {
    trace.0.borrowed_allocation_ranges()
}

/// 预检要移交的原区域，不能把释放时将销毁的来源目录和切点也交给新句柄。
pub fn round_trace_region_ranges(trace: &crate::RoundUnionTrace) -> Result<[[usize; 2]; 4]> {
    trace.0.region().borrowed_allocation_ranges()
}

pub fn disk_union(disks: &[Disk], outer: u64, cancel: CancellationToken<'_>) -> Result<Region> {
    let outer = super::with_state_covered(outer, cancel)?;
    let cost = size_of::<([&[Disk]; 4], [Result<Region>; 4], [u64; 4])>();
    publish_disk_union(disks, cancel, with_control(outer, cost)?).map(Region)
}

pub fn disk_contacts(disks: &[Disk], outer: u64, cancel: CancellationToken<'_>) -> Result<DiskContacts> {
    let cost = size_of::<([&[Disk]; 4], [Result<DiskContacts>; 4], [u64; 4])>();
    publish_disk_contacts(disks, cancel, with_control(outer, cost)?)
}

pub fn round_clearances(
    input: [&[RoundSegment]; 2], threshold_nm: u32, outer: u64, cancel: CancellationToken<'_>,
) -> Result<RoundSegmentClearances> {
    let cost = size_of::<([[&[RoundSegment]; 2]; 4], [Result<RoundSegmentClearances>; 4], [u64; 4])>();
    publish_round_segment_clearances(input, threshold_nm, cancel, with_control(outer, cost)?)
}

pub fn delaunay(points: &PointSet, outer: u64, cancel: CancellationToken<'_>) -> Result<Triangulation> {
    let cost = size_of::<([&PointSet; 4], [Result<Triangulation>; 4], [u64; 4])>();
    cosmos_triangulation_checker::delaunay(points, cancel, with_control(outer, cost)?)
}

pub fn constrained_delaunay(input: CdtInput<'_>, outer: u64, cancel: CancellationToken<'_>) -> Result<Triangulation> {
    let cost = size_of::<([CdtInput<'_>; 4], [Result<Triangulation>; 4], [u64; 4])>();
    cosmos_triangulation_checker::constrained_delaunay(input, cancel, with_control(outer, cost)?)
}

pub fn minkowski(input: [Option<CdtInput<'_>>; 2], outer: u64, cancel: CancellationToken<'_>) -> Result<Region> {
    let cost = size_of::<([Option<CdtInput<'_>>; 8], [Result<Region>; 4], [u64; 4])>();
    cosmos_region_boundary_checker::polygon_minkowski_sum(input, cancel, with_control(outer, cost)?).map(Region)
}

pub fn convex_offset(points: &[Point], radius: u32, outer: u64, cancel: CancellationToken<'_>) -> Result<AlgebraicRegion> {
    let outer = super::with_state_covered(outer, cancel)?;
    let cost = size_of::<([&[Point]; 4], [Result<AlgebraicRegion>; 4], [u64; 4])>();
    crate::algebraic_region::construct::publish(points, Some(radius), cancel, with_control(outer, cost)?)
        .map(AlgebraicRegion)
}

pub fn convex_inset(points: &[Point], radius: u32, regular: bool, outer: u64, cancel: CancellationToken<'_>) -> Result<ConvexInset> {
    let outer = super::with_state_covered(outer, cancel)?;
    let cost = size_of::<([&[Point]; 4], [Result<ConvexInset>; 4], [u64; 4])>();
    let result = crate::algebraic_region::inset::inset_with_outer_control(points, radius, cancel, with_control(outer, cost)?)?;
    Ok(match result {
        ConvexInset::Empty => ConvexInset::Area(AlgebraicRegion(PublishedAlgebraicRegion::empty())),
        ConvexInset::Point(_) | ConvexInset::Segment(_) if regular => {
            ConvexInset::Area(AlgebraicRegion(PublishedAlgebraicRegion::empty()))
        }
        value => value,
    })
}
