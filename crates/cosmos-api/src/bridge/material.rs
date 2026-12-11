//! C Bridge 同步材料运算的具名计量适配。
use super::{MaterialBooleanOperation, with_control};
use crate::{CancellationToken, AlgebraicRegion, DirectedContour, PointSet, Region, Result, WireSet};
use cosmos_region_boundary_checker::{
    AlgebraicOperands, boolean_algebraic_regions, buffer_published_points, buffer_published_wire,
    clip_published_wire, erode_published_region, offset_published_region_with_outer_control,
};
use cosmos_support_checker::{SupportBooleanOperation, boolean_published_supports_with_outer_control, publish_integer_support};
use core::mem::size_of;

pub use cosmos_pointset::PointBatch;

pub fn point_set(points: PointBatch<'_>, outer: u64, cancel: Option<&crate::CancellationState>) -> Result<PointSet> {
    let outer = super::with_state_covered(outer, cancel.map_or(CancellationToken::empty(), crate::CancellationState::token))?;
    let control = size_of::<([PointBatch<'_>; 3], [Result<PointSet>; 3], [u64; 4])>();
    cosmos_pointset::create_point_set_with_outer_control(points, cancel, with_control(outer, control)?)
}

pub fn point_boolean(a: &PointSet, b: &PointSet, op: MaterialBooleanOperation, outer: u64, cancel: Option<&crate::CancellationState>) -> Result<PointSet> {
    let outer = super::with_state_covered(outer, cancel.map_or(CancellationToken::empty(), crate::CancellationState::token))?;
    use cosmos_pointset::PointSetOperation as Operation;
    let op = match op {
        MaterialBooleanOperation::Union => Operation::Union,
        MaterialBooleanOperation::Intersection => Operation::Intersection,
        MaterialBooleanOperation::Difference => Operation::Difference,
        MaterialBooleanOperation::SymmetricDifference => Operation::SymmetricDifference,
    };
    let control = size_of::<([&PointSet; 6], [Result<PointSet>; 3], [Operation; 3], [u64; 4])>();
    cosmos_pointset::apply_point_set_operation_with_outer_control(a, b, op, cancel, with_control(outer, control)?)
}

pub fn wire(contours: &[DirectedContour<'_>], outer: u64, cancel: CancellationToken<'_>) -> Result<WireSet> {
    let outer = super::with_state_covered(outer, cancel)?;
    let control = size_of::<([&[DirectedContour<'_>]; 2], [Result<WireSet>; 2], u64)>();
    publish_integer_support(contours, cancel, with_control(outer, control)?).map(WireSet)
}

pub fn wire_boolean(a: &WireSet, b: &WireSet, op: MaterialBooleanOperation, outer: u64, cancel: CancellationToken<'_>) -> Result<WireSet> {
    let outer = super::with_state_covered(outer, cancel)?;
    let op = match op {
        MaterialBooleanOperation::Union => SupportBooleanOperation::Union,
        MaterialBooleanOperation::Intersection => SupportBooleanOperation::Intersection,
        MaterialBooleanOperation::Difference => SupportBooleanOperation::Difference,
        MaterialBooleanOperation::SymmetricDifference => SupportBooleanOperation::SymmetricDifference,
    };
    let control = size_of::<([&WireSet; 6], [Result<WireSet>; 3], [SupportBooleanOperation; 3], [u64; 4])>();
    boolean_published_supports_with_outer_control(&a.0, &b.0, op, cancel, with_control(outer, control)?)
        .map(WireSet)
}

/// 保留材料内的非零闭曲段，或返回材料外开曲段的闭包。
pub fn clip(wire: &WireSet, region: &Region, outside: bool, outer: u64, cancel: CancellationToken<'_>) -> Result<WireSet> {
    let control = size_of::<([&WireSet; 3], [&Region; 3], [Result<WireSet>; 3], [bool; 2], [u64; 4])>();
    clip_published_wire(&wire.0, &region.0, outside, cancel, with_control(outer, control)?).map(WireSet)
}

/// 普通与代数材料有序组合。左、右位置始终沿用调用者的操作数次序。
pub fn algebraic_boolean(input: crate::AlgebraicOperands<'_>, op: MaterialBooleanOperation, outer: u64, cancel: CancellationToken<'_>) -> Result<AlgebraicRegion> {
    let outer = super::with_state_covered(outer, cancel)?;
    let control = size_of::<([crate::AlgebraicOperands<'_>; 3], [AlgebraicOperands<'_>; 3],
        [Result<AlgebraicRegion>; 3], [MaterialBooleanOperation; 4], [u64; 4])>();
    let input = match input {
        crate::AlgebraicOperands::Both(a, b) => AlgebraicOperands::Both(&a.0, &b.0),
        crate::AlgebraicOperands::LegacyLeft(a, b) => AlgebraicOperands::LegacyLeft(&a.0, &b.0),
        crate::AlgebraicOperands::LegacyRight(a, b) => AlgebraicOperands::LegacyRight(&a.0, &b.0),
    };
    boolean_algebraic_regions(input, op, cancel, with_control(outer, control)?).map(AlgebraicRegion)
}

pub fn buffer_points(source: &PointSet, twice_radius: u64, outer: u64, cancel: CancellationToken<'_>) -> Result<Region> {
    let outer = super::with_state_covered(outer, cancel)?;
    let control = size_of::<([&PointSet; 3], [Result<Region>; 3], [u64; 4])>();
    buffer_published_points(source, twice_radius, cancel, with_control(outer, control)?).map(Region)
}

pub fn buffer_wire(source: &WireSet, twice_radius: u64, outer: u64, cancel: CancellationToken<'_>) -> Result<AlgebraicRegion> {
    let outer = super::with_state_covered(outer, cancel)?;
    let control = size_of::<([&WireSet; 3], [Result<AlgebraicRegion>; 3], [u64; 4])>();
    buffer_published_wire(&source.0, twice_radius, cancel, with_control(outer, control)?).map(AlgebraicRegion)
}

pub fn offset(region: &Region, radius: u32, outer: u64, cancel: CancellationToken<'_>) -> Result<AlgebraicRegion> {
    let outer = super::with_state_covered(outer, cancel)?;
    let control = size_of::<([&Region; 3], [Result<AlgebraicRegion>; 3], [u32; 2], [u64; 4])>();
    offset_published_region_with_outer_control(&region.0, radius, cancel, with_control(outer, control)?).map(AlgebraicRegion)
}

pub fn inset(region: &Region, radius: u32, outer: u64, cancel: CancellationToken<'_>) -> Result<AlgebraicRegion> {
    let outer = super::with_state_covered(outer, cancel)?;
    use cosmos_region_boundary_checker::PublishedErosion;
    let control = size_of::<([&Region; 3], [Result<AlgebraicRegion>; 3], [Result<PublishedErosion>; 3], [u32; 2], [u64; 4])>();
    let result = erode_published_region(&region.0, radius, true, cancel, with_control(outer, control)?)?;
    Ok(AlgebraicRegion(result.area))
}

pub fn as_region(region: &AlgebraicRegion, outer: u64, cancel: CancellationToken<'_>) -> Result<Option<Region>> {
    let outer = if region.is_empty() { outer } else { super::with_state_covered(outer, cancel)? };
    let control = size_of::<([&AlgebraicRegion; 3], [Result<Option<Region>>; 3], [u64; 4])>();
    region.0.to_region(cancel, with_control(outer, control)?).map(|region| region.map(Region))
}

pub fn region_ranges(region: &Region) -> Result<[[usize; 2]; 2]> {
    region.0.borrowed_allocation_ranges()
}

pub fn wire_ranges(wire: &WireSet) -> Result<[[usize; 2]; 2]> {
    wire.0.borrowed_allocation_ranges()
}

pub fn algebraic_region_ranges(region: &AlgebraicRegion) -> Result<[[usize; 2]; 4]> {
    region.0.borrowed_allocation_ranges()
}
