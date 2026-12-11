use super::with_control;
use crate::{CancellationToken, AlgebraicRegion, CdtInput, ConvexInset, Disk, DiskContacts, Point, PointSet, Region,
    RegionParts, Result, RoundSegment, RoundSegmentClearances, Triangulation, WireNetwork, WireSet};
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
